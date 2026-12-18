use laravel::db::{Transaction, col};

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
            table.index(["company_id"]).name("fk_price_types_company");
        })
        .await?;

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
            table.index(["name"]).name("idx_category_name");
            table.index(["active"]).name("idx_category_active");
            table.index(["company_id"]).name("fk_categories_company");
        })
        .await?;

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
            table.index(["code"]).name("idx_product_code");
            table.index(["name"]).name("idx_product_name");
            table.index(["category_id"]).name("idx_product_category");
            table.index(["composite"]).name("idx_product_composite");
            table.index(["active"]).name("idx_product_active");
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
            table.check("chk_pc_quantity", col("quantity").ge("0.0001"));
            table.index(["parent_product_id"]).name("idx_pc_parent");
            table.index(["component_product_id"]).name("idx_pc_component");
            table.index(["company_id"]).name("fk_product_components_company");
        })
        .await?;

    tx.schema()
        .create("product_code_sequence", |table| {
            table.big_integer("id").auto_increment();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_product_code_sequence_company");
            table.index(["company_id"]).name("fk_product_code_sequence_company");
        })
        .await?;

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
            table.index(["product_id"]).name("idx_product_prices_product_id");
            table.index(["price_type_id"]).name("idx_product_prices_price_type_id");
            table.index(["company_id"]).name("fk_product_prices_company");
        })
        .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_products_name_trgm ON products USING gin (name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_products_code_trgm ON products USING gin (code gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_products_report_category_name ON products (category_id, name)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_products_report_active_category ON products (active, category_id)").statement().await?;
    Ok(())
}
