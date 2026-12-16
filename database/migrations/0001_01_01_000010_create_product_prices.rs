use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("product_prices", |table| {
            table.uuid("id");
            table.uuid("product_id");
            table.uuid("price_type_id");
            table.decimal("price", 19, 4);
            table.decimal("profit_margin", 5, 2).nullable();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["product_id", "price_type_id"]).name("product_prices_uq_product_price_type");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_product_prices_company");
            table.foreign(["price_type_id"]).references("price_types", ["id"]).name("fk_product_prices_price_type");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_product_prices_product").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("product_prices", |table| {
            table.index(["product_id"]).name("idx_product_prices_product_id");
        })
        .await?;
    tx.schema()
        .alter("product_prices", |table| {
            table.index(["price_type_id"]).name("idx_product_prices_price_type_id");
        })
        .await?;
    tx.schema()
        .alter("product_prices", |table| {
            table.index(["company_id"]).name("fk_product_prices_company");
        })
        .await?;
    Ok(())
}
