use laravel::db;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::application::services::sales_stock_service::StockAllocation;
use crate::features::sales::invoices::domain::entity::invoice::Invoice;
use crate::features::sales::invoices::domain::entity::r#return::Return;
use crate::features::sales::invoices::domain::exceptions::InvoiceError;
use crate::features::sales::orders::domain::entity::order::Order;
use crate::features::sales::quotes::domain::entity::quote::Quote;

pub fn order_allocations(order: &Order) -> Vec<StockAllocation> {
    order
        .lines()
        .iter()
        .flat_map(|line| {
            line.allocations().iter().map(|allocation| StockAllocation {
                warehouse_id: allocation.warehouse_id(),
                product_id: line.product_id(),
                quantity: allocation.allocated(),
            })
        })
        .collect()
}

pub fn quote_allocations(quote: &Quote) -> Vec<StockAllocation> {
    quote
        .lines()
        .iter()
        .flat_map(|line| {
            line.allocations().iter().map(|allocation| StockAllocation {
                warehouse_id: allocation.warehouse_id(),
                product_id: line.product_id(),
                quantity: allocation.allocated_quantity(),
            })
        })
        .collect()
}

pub fn invoice_allocations(invoice: &Invoice) -> Vec<StockAllocation> {
    invoice
        .lines()
        .iter()
        .flat_map(|line| {
            line.allocations().iter().map(|allocation| StockAllocation {
                warehouse_id: allocation.warehouse_id(),
                product_id: line.product_id(),
                quantity: allocation.allocated(),
            })
        })
        .collect()
}

pub fn return_allocations(returned: &Return) -> Vec<StockAllocation> {
    returned
        .lines()
        .iter()
        .flat_map(|line| {
            line.allocations().iter().map(|allocation| StockAllocation {
                warehouse_id: allocation.warehouse_id(),
                product_id: line.product_id(),
                quantity: allocation.allocated(),
            })
        })
        .collect()
}

pub async fn invoice_remaining_allocations(invoice_id: Uuid) -> Result<Vec<StockAllocation>, InvoiceError> {
    #[derive(Debug, db::FromRow)]
    struct RemainingAllocationRow {
        product_id: Uuid,
        warehouse_id: Uuid,
        quantity: f64,
    }
    let rows: Vec<RemainingAllocationRow> = db::query!(
        "SELECT il.product_id,
                ila.warehouse_id,
                (ila.allocated - COALESCE((
                    SELECT SUM(rla.allocated)
                    FROM return_line_allocations rla
                    JOIN return_lines rl ON rl.id = rla.return_line_id
                    JOIN returns r ON r.id = rl.return_id
                    WHERE rl.invoice_line_id = il.id
                      AND rla.warehouse_id = ila.warehouse_id
                      AND r.invoice_id = {invoice_id}
                      AND r.status <> 'CANCELLED'
                ), 0))::double precision AS quantity
         FROM invoice_line_allocations ila
         JOIN invoice_lines il ON il.id = ila.invoice_line_id
         WHERE il.invoice_id = {invoice_id}"
    )
    .select_as()
    .await?;
    Ok(rows
        .into_iter()
        .filter(|row| row.quantity > 0.0)
        .map(|row| StockAllocation {
            warehouse_id: row.warehouse_id,
            product_id: row.product_id,
            quantity: row.quantity,
        })
        .collect())
}
