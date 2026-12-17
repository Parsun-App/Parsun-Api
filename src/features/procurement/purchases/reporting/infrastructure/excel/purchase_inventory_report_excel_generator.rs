use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::PurchaseInventoryReportData;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_excel_port::PurchaseInventoryReportExcelPort;

#[derive(Clone, Default)]
pub struct PurchaseInventoryReportExcelGenerator;

impl PurchaseInventoryReportExcelGenerator {
    pub fn new() -> Self {
        Self
    }
}

fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn string_cell(value: &str) -> String {
    format!(
        "<Cell><Data ss:Type=\"String\">{}</Data></Cell>",
        escape_xml(value)
    )
}

fn number_cell(value: f64) -> String {
    format!(
        "<Cell><Data ss:Type=\"Number\">{value}</Data></Cell>"
    )
}

impl PurchaseInventoryReportExcelPort for PurchaseInventoryReportExcelGenerator {
    fn generate_excel(&self, data: &PurchaseInventoryReportData) -> Result<Vec<u8>, PurchaseError> {
        let headers = ["Producto", "Almacen", "Stock", "Minimo", "Fabricando", "Enviado", "Recibiendo", "Confirmado"];
        let mut rows = Vec::new();
        for group in data.groups() {
            let label = format!("{} - {} ({})", group.product_code, group.product_name, group.category_name);
            for row in &group.warehouses {
                rows.push(vec![
                    label.clone(),
                    row.warehouse_name.clone(),
                    row.stock.to_string(),
                    row.minimum_stock.to_string(),
                    row.manufacturing.to_string(),
                    row.sent.to_string(),
                    row.receiving.to_string(),
                    row.confirmed.to_string(),
                ]);
            }
        }
        Ok(crate::shared::infrastructure::report::xlsx::render(&headers, &rows))
    }
}
