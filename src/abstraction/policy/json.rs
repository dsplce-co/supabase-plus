use serde_json::{Value, json};

use super::{PolicyReport, RowsReport, Standing, Verdict};

impl Verdict {
    fn json(&self, identity: &str) -> Value {
        match self {
            Self::NotApplicable => json!({ "identity": identity, "result": "not_applicable" }),
            Self::NoGrant => json!({ "identity": identity, "result": "no_grant" }),
            Self::Rows { passing, total } => json!({
                "identity": identity,
                "result": "rows",
                "passing": passing,
                "total": total,
            }),
            Self::Allows(allowed) => json!({
                "identity": identity,
                "result": if *allowed { "allows" } else { "denies" },
            }),
            Self::ByRow => json!({ "identity": identity, "result": "by_row" }),
            Self::Failed(error) => {
                json!({ "identity": identity, "result": "error", "error": error })
            }
        }
    }
}

impl PolicyReport {
    pub fn to_json(&self) -> String {
        let policies: Vec<_> = self
            .rows
            .iter()
            .map(|row| {
                let verdicts: Vec<_> = self
                    .identities
                    .iter()
                    .zip(&row.verdicts)
                    .map(|(identity, verdict)| verdict.json(&identity.label))
                    .collect();

                json!({
                    "table": row.table,
                    "policy": row.name,
                    "command": row.command,
                    "note": row.note,
                    "verdicts": verdicts,
                })
            })
            .collect();

        let mut report = json!({ "policies": policies });

        if let Some(new_row) = &self.new_row {
            let standings: Vec<_> = self
                .identities
                .iter()
                .enumerate()
                .map(|(index, identity)| {
                    let (status, error) = match self.standing(new_row, index) {
                        Standing::Unchecked => ("unchecked", None),
                        Standing::Blocked(error) => ("blocked", Some(error)),
                        Standing::SelectBlocked(error) => ("select_blocked", Some(error)),
                        Standing::Unguarded => ("passes_rls_off", None),
                        Standing::Passes => ("passes", None),
                    };

                    json!({ "identity": identity.label, "status": status, "error": error })
                })
                .collect();

            report["standings"] = json!(standings);
            report["computed"] = json!(self.computed());
        }

        format!("{report:#}")
    }
}

impl RowsReport {
    pub fn to_json(&self) -> String {
        let identities: Vec<_> = self
            .sights
            .iter()
            .map(|sight| match &sight.rows {
                Ok(visible) => json!({
                    "identity": sight.label,
                    "count": visible.count,
                    "rows": visible.rows,
                }),
                Err(error) => json!({ "identity": sight.label, "error": error }),
            })
            .collect();

        format!(
            "{:#}",
            json!({
                "table": self.table,
                "total": self.total,
                "columns": self.columns,
                "identities": identities,
            })
        )
    }
}
