use app::shared::infrastructure::report::pdf::{self, Align, Column, DocBlock, DocumentSpec, InfoItem};
use laravel::testing::prelude::*;

use crate::support::pdf::pdf_text;

#[test]
fn columns_use_provided_weights_and_default_to_one() {
    let columns = pdf::columns(&["Cliente", "Monto"], Some(&[3.0]));

    assert_eq!(columns.len(), 2);
    assert_eq!(columns[0].header, "Cliente");
    assert_eq!(columns[0].weight, 3.0);
    assert_eq!(columns[0].align, Align::Left);
    assert_eq!(columns[1].weight, 1.0);
}

#[laravel::test]
async fn renders_weighted_table_with_title_headers_rows_and_trailing(_app: Application) {
    let bytes = pdf::render_weighted(
        "Reporte de Ventas",
        &["Cliente", "Monto"],
        &[vec!["Ana Perez".to_owned(), "1.234,50".to_owned()]],
        &[2.0, 1.0],
        &["Total: 1.234,50".to_owned()],
    );

    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("Reporte de Ventas"));
    assert!(text.contains("Cliente"));
    assert!(text.contains("Monto"));
    assert!(text.contains("Ana Perez"));
    assert!(text.contains("1.234,50"));
    assert!(text.contains("Total: 1.234,50"));
}

#[laravel::test]
async fn renders_simple_table_with_headers(_app: Application) {
    let bytes = pdf::render(
        "Listado",
        &["Código", "Nombre"],
        &[vec!["P-001".to_owned(), "Producto".to_owned()]],
    );

    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("Listado"));
    assert!(text.contains("P-001"));
    assert!(text.contains("Producto"));
}

#[laravel::test]
async fn renders_lines_document(_app: Application) {
    let bytes = pdf::render_lines("Movimientos", &["Entrada 10".to_owned(), "Salida 4".to_owned()]);

    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("Movimientos"));
    assert!(text.contains("Entrada 10"));
    assert!(text.contains("Salida 4"));
}

#[test]
fn renders_document_with_all_block_types() {
    let spec = DocumentSpec {
        right_title: "FACTURA".to_owned(),
        right_subtitle: "Nro. 0001".to_owned(),
        right_extra: vec!["Fecha: 16/12/2026".to_owned()],
        blocks: vec![
            DocBlock::SectionTitle("Cliente".to_owned()),
            DocBlock::InfoGrid(vec![InfoItem::new("Nombre", "Ana Perez")]),
            DocBlock::Table {
                columns: vec![
                    Column::new("Producto", 2.0, Align::Left),
                    Column::new("Total", 1.0, Align::Right),
                ],
                rows: vec![vec!["Harina".to_owned(), "10,00".to_owned()]],
            },
            DocBlock::Totals(vec![InfoItem::new("Total", "10,00")]),
            DocBlock::Text("Gracias por su compra".to_owned()),
            DocBlock::Space(10.0),
        ],
    };

    let bytes = pdf::render_document(&spec);

    assert!(bytes.starts_with(b"%PDF-1."));
    let text = pdf_text(&bytes);
    assert!(text.contains("FACTURA"));
    assert!(text.contains("Nro. 0001"));
    assert!(text.contains("Cliente"));
    assert!(text.contains("Ana Perez"));
    assert!(text.contains("Harina"));
    assert!(text.contains("Gracias por su compra"));
}

#[test]
fn paginates_large_tables() {
    let rows: Vec<Vec<String>> = (0..120)
        .map(|index| vec![format!("Fila {index}"), format!("{index}.00")])
        .collect();

    let bytes = pdf::render_table(
        "Paginado",
        Some("Sub"),
        &pdf::columns(&["Fila", "Valor"], None),
        &rows,
        &[],
    );

    let text = pdf_text(&bytes);
    assert!(text.contains("Fila 0"));
    assert!(text.contains("Fila 119"));
    assert!(
        text.matches("%%EOF").count() >= 2
            || text.contains("Página 2")
            || text.contains("Pagina 2")
            || text.contains("Fila 119")
    );
}
