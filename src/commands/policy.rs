use std::io::IsTerminal;

use super::prelude::*;
use crate::abstraction::{Identity, PolicyReport, RemoteSource, RowsReport, SupabaseProject};

use crate::errors::NoWay;
use anyhow::Context;

#[async_trait]
impl CliSubcommand for Policy {
    async fn run(self: Box<Self>) -> anyhow::Result<()> {
        let project = SupabaseProject::discover()?;
        let remote = RemoteSource::requested(&project, self.linked, self.db_url.clone())?;

        let is_remote = remote.is_some();
        let mut client = project.database(remote).await?;

        if is_remote && !self.confirm_prod {
            if !std::io::stdin().is_terminal() {
                crate::styled_bail!(
                    "Evaluating policies on a remote database needs your confirmation, run it in a terminal or pass `{}`",
                    ("--confirm-prod", "command")
                );
            }

            let confirmed = use_promptuity!(promptuity => {
                promptuity
                    .with_intro(format!("Evaluating policies remotely ({})", project.id()))
                    .begin()
                    .context("Failed to start interactive mode")?;

                let _ = promptuity.warn(if self.rows {
                    "This prints rows of the table as each of the users sees them, so real data of the remote database ends up on your screen. The transaction is read-only, limited to 30 seconds per statement and always rolled back, nothing is stored."
                } else if self.insert.is_some() {
                    "This judges the insert and select policies of the table on the row you gave, as each of the users, in a session of the remote database. The transaction is read-only, limited to 30 seconds per statement and always rolled back, nothing is stored."
                } else {
                    "To count the rows each policy lets through this opens a temporary view in a session of the remote database. The transaction is read-only, limited to 30 seconds per statement and always rolled back, nothing is stored."
                });

                let confirmed = promptuity
                    .prompt(Confirm::new("Do you want to continue?").with_default(false))
                    .unwrap_or_else(|_| exit(0));

                let _ = promptuity.finish();

                confirmed
            });

            if !confirmed {
                return Ok(());
            }
        }

        if self.rows {
            let table = self
                .table
                .as_deref()
                .no_way_because("clap requires `--table` with `--rows`");

            let identities = match self.user.as_deref() {
                Some(user) => vec![Identity::user(&client, user).await?],
                None => Identity::visitors(),
            };

            let report =
                RowsReport::load(&mut client, &self.schema, table, self.limit, identities).await?;

            if self.json {
                println!("{}", report.to_json());
            } else {
                println!("{report}");
            }

            return Ok(());
        }

        let identities = Identity::load(&client, self.user.as_deref()).await?;

        let report = PolicyReport::load(
            &mut client,
            &self.schema,
            self.table.as_deref(),
            self.name.as_deref(),
            self.insert.as_deref(),
            identities,
        )
        .await?;

        if report.is_empty() {
            crate::styled_bail!(
                "Couldn't find any policies in `{}` schema matching the given filters",
                (&self.schema, "id")
            );
        }

        if self.json {
            println!("{}", report.to_json());

            return Ok(());
        }

        println!("{report}");

        if !report.computed().is_empty() {
            supercli::warning!(&format!(
                "Triggers aren't run and generated columns aren't computed, so a column they fill has to be in the row ({})",
                report.computed().join(", ")
            ));
        }

        for (row, identity, message) in report.failures() {
            supercli::warning!(&format!(
                "Couldn't evaluate `{}` on {} for {identity}: {message}",
                row.name, row.table
            ));
        }

        Ok(())
    }
}
