pub mod config;
pub mod excel;
pub mod pdf;
pub mod persistence;
pub mod web;

pub fn encode_csv(headers: &[&str], rows: &[Vec<String>]) -> Vec<u8> {
    let mut output = String::new();
    output.push_str(
        &headers
            .iter()
            .map(|value| escape_csv(value))
            .collect::<Vec<_>>()
            .join(","),
    );
    output.push('\n');
    for row in rows {
        output.push_str(
            &row.iter()
                .map(|value| escape_csv(value))
                .collect::<Vec<_>>()
                .join(","),
        );
        output.push('\n');
    }
    output.into_bytes()
}

fn escape_csv(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') || value.contains('\r') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}
