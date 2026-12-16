use app::shared::infrastructure::report::xlsx;

#[test]
fn renders_valid_xlsx_workbook_buffer() {
    let bytes = xlsx::render(
        &["Cliente", "Monto"],
        &[vec!["Ana Perez".to_owned(), "1.234,50".to_owned()]],
    );

    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(bytes.len() > 500);
}

#[test]
fn renders_empty_xlsx_workbook() {
    let bytes = xlsx::render(&[], &[]);

    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(bytes.len() > 100);
}
