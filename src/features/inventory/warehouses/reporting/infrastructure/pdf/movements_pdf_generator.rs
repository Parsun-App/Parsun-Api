use crate::features::inventory::warehouses::reporting::application::dto::response::movement_report_response::MovementReportResponse;
use crate::features::inventory::warehouses::reporting::application::ports::out::movements_pdf_port::MovementsPdfPort;
use crate::shared::infrastructure::report::messages;
use crate::shared::infrastructure::report::pdf::{self, Align, Column};

#[derive(Clone, Default)]
pub struct MovementsPdfGenerator;
impl MovementsPdfGenerator {
    pub fn new() -> Self {
        Self
    }
}

impl MovementsPdfPort for MovementsPdfGenerator {
    fn generate_pdf(&self, items: &[MovementReportResponse]) -> Vec<u8> {
        let columns = vec![
            Column::new(messages::text("inventory.warehouses.reports.date"), 2.0, Align::Center),
            Column::new(
                messages::text("inventory.warehouses.reports.warehouse"),
                2.5,
                Align::Left,
            ),
            Column::new(messages::text("inventory.warehouses.reports.product"), 3.0, Align::Left),
            Column::new(messages::text("inventory.warehouses.reports.sku"), 1.5, Align::Center),
            Column::new(messages::text("inventory.warehouses.reports.type"), 2.0, Align::Center),
            Column::new(
                messages::text("inventory.warehouses.reports.quantity"),
                1.2,
                Align::Right,
            ),
            Column::new(
                messages::text("inventory.warehouses.reports.previousStock"),
                1.5,
                Align::Right,
            ),
            Column::new(
                messages::text("inventory.warehouses.reports.newStock"),
                1.5,
                Align::Right,
            ),
            Column::new(messages::text("inventory.warehouses.reports.notes"), 3.0, Align::Left),
        ];
        let rows = items
            .iter()
            .map(|item| {
                vec![
                    if item.created_at.trim().is_empty() {
                        "-".to_owned()
                    } else {
                        messages::datetime_dd_mm_yyyy(&item.created_at)
                    },
                    item.warehouse_name.clone(),
                    item.product_name.clone(),
                    item.sku.clone(),
                    messages::code(&item.movement_type),
                    messages::decimal_es(item.quantity, 2),
                    messages::decimal_es(item.previous_stock, 2),
                    messages::decimal_es(item.new_stock, 2),
                    item.notes.clone().unwrap_or_else(|| "-".to_owned()),
                ]
            })
            .collect::<Vec<_>>();
        let subtitle = format!(
            "{}{}",
            messages::text("inventory.warehouses.reports.generatedOn"),
            messages::today_dd_mm_yyyy()
        );
        pdf::render_table(
            &messages::text("inventory.warehouses.reports.stockMovementHistory"),
            Some(&subtitle),
            &columns,
            &rows,
            &[],
        )
    }
}
