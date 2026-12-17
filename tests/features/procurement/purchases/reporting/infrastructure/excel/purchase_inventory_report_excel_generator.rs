use app::features::procurement::purchases::reporting::application::{
    dto::model::{
        purchase_inventory_report_data::{PurchaseInventoryReportData, PurchaseInventoryReportTotals},
        purchase_inventory_report_filter::PurchaseInventoryGroupBy,
        purchase_inventory_report_row::PurchaseInventoryReportRow,
    },
    ports::out::purchase_inventory_report_excel_port::PurchaseInventoryReportExcelPort,
};
use app::features::procurement::purchases::reporting::infrastructure::excel::purchase_inventory_report_excel_generator::PurchaseInventoryReportExcelGenerator;

fn sample_row(warehouse_name: &str, stock: f64) -> PurchaseInventoryReportRow {
    PurchaseInventoryReportRow {
        product_code: "P-001".into(),
        product_name: "Harina".into(),
        category_name: "Alimentos".into(),
        warehouse_name: warehouse_name.into(),
        stock,
        minimum_stock: 5.0,
        manufacturing: 1.0,
        sent: 2.0,
        receiving: 3.0,
        confirmed: 4.0,
        returned: 0.5,
    }
}

#[test]
fn generates_xlsx_workbook_with_inventory_rows() {
    let data = PurchaseInventoryReportData {
        rows: vec![sample_row("Principal", 10.0), sample_row("Secundario", 4.0)],
        totals: PurchaseInventoryReportTotals {
            stock: 14.0,
            minimum_stock: 5.0,
            manufacturing: 1.0,
            sent: 2.0,
            receiving: 3.0,
            confirmed: 4.0,
            returned: 0.5,
        },
    };

    let bytes = PurchaseInventoryReportExcelGenerator::new()
        .generate_excel(&data, PurchaseInventoryGroupBy::Warehouse)
        .expect("excel");
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert!(bytes.len() > 500);
}

#[test]
fn groups_rows_by_product_and_category_and_sums_warehouses() {
    let data = PurchaseInventoryReportData {
        rows: vec![sample_row("Principal", 10.0), sample_row("Secundario", 4.0)],
        totals: PurchaseInventoryReportTotals {
            stock: 14.0,
            minimum_stock: 5.0,
            manufacturing: 1.0,
            sent: 2.0,
            receiving: 3.0,
            confirmed: 4.0,
            returned: 0.5,
        },
    };
    let groups = data.groups();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].warehouses.len(), 2);
    assert_eq!(groups[0].stock, 14.0);
    assert_eq!(groups[0].manufacturing, 2.0);
    assert_eq!(groups[0].returned, 1.0);
}
