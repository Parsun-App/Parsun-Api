use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("categories", |table| {
            table.uuid("id");
            table.string("name").length(100);
            table.string("description").length(300).nullable();
            table.boolean("active").default(true);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["name"]).name("categories_name");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_categories_company");
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["name"]).name("idx_category_name");
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["active"]).name("idx_category_active");
        })
        .await?;
    tx.schema()
        .alter("categories", |table| {
            table.index(["company_id"]).name("fk_categories_company");
        })
        .await?;
    Ok(())
}
