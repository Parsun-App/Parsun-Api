use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("products", |table| {
            table.uuid("id");
            table.string("code").length(50);
            table.string("name").length(200);
            table.string("description").length(500).nullable();
            table.uuid("category_id");
            table.boolean("composite").default(false);
            table.string("base_unit").length(20).default("UNIT");
            table.boolean("sell_by_lot").default(false);
            table.string("lot_type").length(20).nullable();
            table.integer("units_per_lot").nullable();
            table.decimal("purchase_price", 15, 2).nullable();
            table.boolean("active").default(true);
            table.string("photo").length(500).nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["code"]).name("products_code");
            table.primary(["id"]);
            table.foreign(["category_id"]).references("categories", ["id"]).name("fk_product_category");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_products_company");
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["code"]).name("idx_product_code");
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["name"]).name("idx_product_name");
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["category_id"]).name("idx_product_category");
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["composite"]).name("idx_product_composite");
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["active"]).name("idx_product_active");
        })
        .await?;
    tx.schema()
        .alter("products", |table| {
            table.index(["company_id"]).name("fk_products_company");
        })
        .await?;
    tx.schema()
        .create("product_components", |table| {
            table.uuid("id");
            table.uuid("parent_product_id");
            table.uuid("component_product_id");
            table.decimal("quantity", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["parent_product_id", "component_product_id"]).name("product_components_uk_parent_component");
            table.primary(["id"]);
            table.foreign(["component_product_id"]).references("products", ["id"]).name("fk_pc_component");
            table.foreign(["parent_product_id"]).references("products", ["id"]).name("fk_pc_parent");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_product_components_company");
        })
        .await?;
    tx.query("ALTER TABLE product_components ADD CONSTRAINT chk_pc_quantity CHECK ((quantity >= 0.0001))").statement().await?;
    tx.schema()
        .alter("product_components", |table| {
            table.index(["parent_product_id"]).name("idx_pc_parent");
        })
        .await?;
    tx.schema()
        .alter("product_components", |table| {
            table.index(["component_product_id"]).name("idx_pc_component");
        })
        .await?;
    tx.schema()
        .alter("product_components", |table| {
            table.index(["company_id"]).name("fk_product_components_company");
        })
        .await?;
    tx.schema()
        .create("product_code_sequence", |table| {
            table.big_integer("id").auto_increment();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_product_code_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("product_code_sequence", |table| {
            table.index(["company_id"]).name("fk_product_code_sequence_company");
        })
        .await?;
    Ok(())
}
