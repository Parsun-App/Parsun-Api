pub fn minimal_pdf(title: &str, lines: &[String]) -> Vec<u8> {
    crate::shared::infrastructure::report::pdf::render_lines(title, lines)
}
