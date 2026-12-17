use laravel::db::{self, AssertSqlSafe};

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_data::{
    PurchaseInventoryReportData, PurchaseInventoryReportTotals,
};
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_filter::PurchaseInventoryReportFilter;
use crate::features::procurement::purchases::reporting::application::dto::model::purchase_inventory_report_row::PurchaseInventoryReportRow;
use crate::features::procurement::purchases::reporting::application::ports::out::purchase_inventory_report_query_gateway::PurchaseInventoryReportQueryGateway;

#[derive(Clone, Default)]
pub struct PostgresPurchaseInventoryReportQueryAdapter;

impl PostgresPurchaseInventoryReportQueryAdapter {
    pub fn new() -> Self {
        Self
    }
}

const BASE_SQL: &str = r#"
WITH report_keys AS (
    SELECT warehouse_id, product_id FROM warehouse_stock
    UNION
    SELECT pla.warehouse_id, pl.product_id
      FROM purchase_line_allocations pla
      JOIN purchase_lines pl ON pl.id = pla.purchase_line_id
    UNION
    SELECT prla.warehouse_id, prl.product_id
      FROM purchase_return_line_allocations prla
      JOIN purchase_return_lines prl ON prl.id = prla.purchase_return_line_id
)
SELECT p.code AS product_code, p.name AS product_name,
       COALESCE(c.name, '') AS category_name, w.name AS warehouse_name,
       COALESCE(ws.quantity, 0)::double precision AS stock,
       COALESCE(ws.minimum_stock, 0)::double precision AS minimum_stock,
       GREATEST(COALESCE(pc.manufacturing, 0) - COALESCE(rc.manufacturing, 0), 0)::double precision AS manufacturing,
       GREATEST(COALESCE(pc.sent, 0) - COALESCE(rc.sent, 0), 0)::double precision AS sent,
       GREATEST(COALESCE(pc.receiving, 0) - COALESCE(rc.receiving, 0), 0)::double precision AS receiving,
       GREATEST(COALESCE(pc.confirmed, 0) - COALESCE(rc.confirmed, 0), 0)::double precision AS confirmed,
       COALESCE(rc.returned, 0)::double precision AS returned
FROM report_keys k
JOIN products p ON p.id = k.product_id
JOIN warehouses w ON w.id = k.warehouse_id
LEFT JOIN categories c ON c.id = p.category_id
LEFT JOIN warehouse_stock ws
       ON ws.warehouse_id = k.warehouse_id
      AND ws.product_id = k.product_id
LEFT JOIN (
    SELECT pla.warehouse_id, pl.product_id,
           SUM(CASE WHEN p.status = 'MANUFACTURING' THEN pla.quantity ELSE 0 END) AS manufacturing,
           SUM(CASE WHEN p.status = 'SENT' THEN pla.quantity ELSE 0 END) AS sent,
           SUM(CASE WHEN p.status = 'RECEIVING' THEN pla.quantity ELSE 0 END) AS receiving,
           SUM(CASE WHEN p.status IN ('CONFIRMED', 'PAID', 'PARTIALLY_PAID', 'OVERDUE')
                    THEN pla.quantity ELSE 0 END) AS confirmed
      FROM purchase_line_allocations pla
      JOIN purchase_lines pl ON pl.id = pla.purchase_line_id
      JOIN purchases p ON p.id = pl.purchase_id
     GROUP BY pla.warehouse_id, pl.product_id
) pc ON pc.warehouse_id = k.warehouse_id
    AND pc.product_id = k.product_id
LEFT JOIN (
    SELECT prla.warehouse_id, prl.product_id,
           SUM(CASE WHEN p.status = 'MANUFACTURING' THEN prla.allocated ELSE 0 END) AS manufacturing,
           SUM(CASE WHEN p.status = 'SENT' THEN prla.allocated ELSE 0 END) AS sent,
           SUM(CASE WHEN p.status = 'RECEIVING' THEN prla.allocated ELSE 0 END) AS receiving,
           SUM(CASE WHEN p.status IN ('CONFIRMED', 'PAID', 'PARTIALLY_PAID', 'OVERDUE')
                    THEN prla.allocated ELSE 0 END) AS confirmed,
           SUM(prla.allocated) AS returned
      FROM purchase_return_line_allocations prla
      JOIN purchase_return_lines prl ON prl.id = prla.purchase_return_line_id
      JOIN purchase_lines pl ON pl.id = prl.purchase_line_id
      JOIN purchases p ON p.id = pl.purchase_id
     GROUP BY prla.warehouse_id, prl.product_id
) rc ON rc.warehouse_id = k.warehouse_id
    AND rc.product_id = k.product_id
WHERE 1 = 1
"#;

#[derive(Debug, db::FromRow)]
struct InventoryRow {
    product_code: String,
    product_name: String,
    category_name: Option<String>,
    warehouse_name: String,
    stock: f64,
    minimum_stock: f64,
    manufacturing: f64,
    sent: f64,
    receiving: f64,
    confirmed: f64,
    returned: f64,
}

impl PurchaseInventoryReportQueryGateway for PostgresPurchaseInventoryReportQueryAdapter {
    async fn find(
        &self,
        filter: &PurchaseInventoryReportFilter,
    ) -> Result<PurchaseInventoryReportData, PurchaseError> {
        let mut sql = String::from(BASE_SQL);
        let mut next_placeholder = 1usize;
        if !filter.warehouse_ids.is_empty() {
            let placeholders: Vec<String> = (0..filter.warehouse_ids.len())
                .map(|index| format!("${}", next_placeholder + index))
                .collect();
            next_placeholder += filter.warehouse_ids.len();
            sql.push_str(&format!(
                " AND k.warehouse_id IN ({}) ",
                placeholders.join(", ")
            ));
        }
        if !filter.category_ids.is_empty() {
            let placeholders: Vec<String> = (0..filter.category_ids.len())
                .map(|index| format!("${}", next_placeholder + index))
                .collect();
            next_placeholder += filter.category_ids.len();
            sql.push_str(&format!(
                " AND p.category_id IN ({}) ",
                placeholders.join(", ")
            ));
        }
        let search_pattern = if filter.search.is_empty() {
            None
        } else {
            let raw = filter
                .search
                .to_lowercase()
                .replace('!', "!!")
                .replace('%', "!%")
                .replace('_', "!_");
            let index = next_placeholder;
            sql.push_str(&format!(
                " AND (lower(p.name) LIKE ${index} ESCAPE '!' OR lower(p.code) LIKE ${index} ESCAPE '!') "
            ));
            Some(format!("%{raw}%"))
        };
        sql.push_str(" ORDER BY p.name ASC, p.code ASC, w.name ASC ");

        let connection = db::default_connection()?;
        let mut query = connection.query(AssertSqlSafe(sql));
        for id in &filter.warehouse_ids {
            query = query.bind(*id);
        }
        for id in &filter.category_ids {
            query = query.bind(*id);
        }
        if let Some(pattern) = search_pattern {
            query = query.bind(pattern);
        }
        let rows: Vec<InventoryRow> = query.select_as().await?;
        let mut result: Vec<PurchaseInventoryReportRow> = Vec::with_capacity(rows.len());
        let mut totals = PurchaseInventoryReportTotals {
            stock: 0.0,
            minimum_stock: 0.0,
            manufacturing: 0.0,
            sent: 0.0,
            receiving: 0.0,
            confirmed: 0.0,
            returned: 0.0,
        };
        for row in rows {
            totals.stock += row.stock;
            totals.minimum_stock += row.minimum_stock;
            totals.manufacturing += row.manufacturing;
            totals.sent += row.sent;
            totals.receiving += row.receiving;
            totals.confirmed += row.confirmed;
            totals.returned += row.returned;
            result.push(PurchaseInventoryReportRow {
                product_code: row.product_code,
                product_name: row.product_name,
                category_name: row.category_name.unwrap_or_default(),
                warehouse_name: row.warehouse_name,
                stock: row.stock,
                minimum_stock: row.minimum_stock,
                manufacturing: row.manufacturing,
                sent: row.sent,
                receiving: row.receiving,
                confirmed: row.confirmed,
                returned: row.returned,
            });
        }
        Ok(PurchaseInventoryReportData {
            rows: result,
            totals,
        })
    }
}
