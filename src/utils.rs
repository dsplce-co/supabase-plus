use cli_table::{
    CellStruct, ColorChoice, Table,
    format::{Border, HorizontalLine, Separator, VerticalLine},
};

use regex::Regex;

use crate::errors::NoWay;

#[macro_export]
macro_rules! use_promptuity {
    ($promptuity:ident => $block:block) => {{
        let mut term = $crate::patched::promptuity::Term::<std::io::Stderr>::default();
        let mut theme = $crate::patched::promptuity::themes::FancyTheme::default();
        let mut $promptuity = $crate::patched::promptuity::Promptuity::new(&mut term, &mut theme);
        let _ = $promptuity.term().clear();

        $block
    }};
}

pub fn escape_for_sh_double_quotes(value: &str) -> String {
    let mut out = String::with_capacity(value.len());

    for char in value.chars() {
        match char {
            '\\' => out.push_str(
                r#"\\#),
            '"'  => out.push_str(r#"\"#,
            ),
            '$' => out.push_str(r#"\$"#),
            '`' => out.push_str(r#"\`"#),
            other => out.push(other),
        }
    }

    out
}

pub fn human_bytes(bytes: u64) -> String {
    let mut value = bytes as f64;
    let mut unit = 0;

    while value >= 1024.0 && unit < 4 {
        value /= 1024.0;
        unit += 1;
    }

    format!("{value:.1} {}", ["B", "KB", "MB", "GB", "TB"][unit])
}

pub fn table(header: Vec<CellStruct>, rows: impl IntoIterator<Item = Vec<CellStruct>>) -> String {
    let line = |left, right, junction| HorizontalLine::new(left, right, junction, '─');
    let vertical = VerticalLine::new('│');

    let border = Border::builder()
        .top(line('╭', '╮', '┬'))
        .bottom(line('╰', '╯', '┴'))
        .left(vertical)
        .right(vertical)
        .build();

    let separator = Separator::builder()
        .column(Some(vertical))
        .title(Some(line('├', '┤', '┼')))
        .build();

    rows.table()
        .title(header)
        .border(border)
        .separator(separator)
        .color_choice(ColorChoice::Never)
        .display()
        .no_way_because("the table is rendered in memory")
        .to_string()
}

pub fn plain_message(error: &anyhow::Error) -> String {
    let styles = Regex::new(r"\x1b\[[0-9;]*m").no_way_because("the regex is 'static");

    styles.replace_all(&format!("{error:#}"), "").to_string()
}

pub fn database_message(error: &tokio_postgres::Error) -> String {
    error
        .as_db_error()
        .map_or_else(|| error.to_string(), |db| db.message().to_string())
}
