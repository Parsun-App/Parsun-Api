use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("price_types", |table| {
            table.uuid("id");
            table.string("name").length(100);
            table.string("description").length(500).nullable();
            table.boolean("active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["name"]).name("price_types_uq_price_type_name");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_price_types_company");
        })
        .await?;
    tx.schema()
        .alter("price_types", |table| {
            table.index(["company_id"]).name("fk_price_types_company");
        })
        .await?;
    Ok(())
}
