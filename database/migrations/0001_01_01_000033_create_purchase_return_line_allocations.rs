use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("purchase_return_line_allocations", |table| {
            table.uuid("id");
            table.uuid("purchase_return_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_prla_company");
            table
                .foreign(["purchase_return_line_id"])
                .references("purchase_return_lines", ["id"])
                .name("fk_prla_line")
                .cascade_on_delete();
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_prla_warehouse");
        })
        .await?;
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
