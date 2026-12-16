use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("-- Allocations for purchase returns: maps returned quantities to warehouses.
CREATE TABLE purchase_return_line_allocations (
id uuid NOT NULL,
purchase_return_line_id uuid NOT NULL,
warehouse_id uuid NOT NULL,
allocated decimal(15,4) NOT NULL,
company_id uuid NOT NULL DEFAULT '92000000-0000-0000-0000-000000000001',
PRIMARY KEY (id),
CONSTRAINT fk_prla_company FOREIGN KEY (company_id) REFERENCES companies (id),
CONSTRAINT fk_prla_line FOREIGN KEY (purchase_return_line_id) REFERENCES purchase_return_lines (id) ON DELETE CASCADE,
CONSTRAINT fk_prla_warehouse FOREIGN KEY (warehouse_id) REFERENCES warehouses (id)
)").statement().await?;
    tx.schema()
        .alter("purchase_return_line_allocations", |table| {
            table.index(["purchase_return_line_id"]).name("idx_prla_line");
        })
        .await?;
    tx.schema()
        .alter("purchase_return_line_allocations", |table| {
            table.index(["warehouse_id"]).name("idx_prla_warehouse");
        })
        .await?;
    tx.schema()
        .alter("purchase_return_line_allocations", |table| {
            table.index(["company_id"]).name("fk_prla_company");
        })
        .await?;
    Ok(())
}
