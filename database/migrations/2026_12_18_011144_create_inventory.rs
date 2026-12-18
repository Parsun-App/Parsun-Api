use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {


    tx.schema()
        .create("warehouses", |table| {
            table.uuid("id");
            table.string("code").length(50);
            table.string("name").length(100);
            table.text("address");
            table.string("postal_code").length(10).nullable();
            table.boolean("active").default(true);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["code"]).name("warehouses_code");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_warehouses_company");
            table.index(["code"]).name("idx_warehouse_code");
            table.index(["name"]).name("idx_warehouse_name");
            table.index(["active"]).name("idx_warehouse_active");
            table.index(["company_id"]).name("fk_warehouses_company");
        })
        .await?;

    tx.schema()
        .create("warehouse_stock", |table| {
            table.uuid("id");
            table.uuid("warehouse_id");
            table.uuid("product_id");
            table.decimal("quantity", 15, 4).default("0.0000");
            table.decimal("reserved", 15, 4).default("0.0000");
            table.timestamp("last_movement_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["warehouse_id", "product_id"]).name("warehouse_stock_uk_warehouse_product");
            table.decimal("minimum_stock", 15, 4).default("0.0000");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_warehouse_stock_company");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_ws_product");
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_ws_warehouse");
            table.index(["warehouse_id"]).name("idx_ws_warehouse");
            table.index(["product_id"]).name("idx_ws_product");
            table.index(["reserved"]).name("idx_ws_reserved");
            table.index(["company_id"]).name("fk_warehouse_stock_company");
        })
        .await?;

    tx.schema()
        .create("stock_movements", |table| {
            table.uuid("id");
            table.uuid("warehouse_id");
            table.uuid("product_id");
            table.string("movement_type").length(30);
            table.decimal("quantity", 15, 4);
            table.decimal("previous_stock", 15, 4);
            table.decimal("new_stock", 15, 4);
            table.uuid("origin_movement_id").nullable();
            table.string("transfer_batch_id").length(50).nullable();
            table.string("reference_type").length(20).nullable();
            table.uuid("reference_id").nullable();
            table.string("reference_number").length(100).nullable();
            table.string("notes").length(500).nullable();
            table.timestamp("created_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_sm_product");
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_sm_warehouse");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_stock_movements_company");
            table.check("chk_sm_quantity", col("quantity").gt(0));
            table.index(["warehouse_id"]).name("idx_sm_warehouse");
            table.index(["product_id"]).name("idx_sm_product");
            table.index(["movement_type"]).name("idx_sm_type");
            table.index(["origin_movement_id"]).name("idx_sm_origin");
            table.index(["transfer_batch_id"]).name("idx_sm_transfer_batch");
            table.index(["created_at"]).name("idx_sm_created");
            table.index(["warehouse_id", "product_id"]).name("idx_sm_warehouse_product");
            table.index(["reference_type", "reference_id"]).name("idx_sm_ref_type_id");
            table.index(["company_id"]).name("fk_stock_movements_company");
        })
        .await?;

    tx.schema()
        .create("customer_warehouse_access", |table| {
            table.uuid("id");
            table.uuid("customer_id");
            table.uuid("warehouse_id");
            table.timestamp("granted_at").use_current();
            table.uuid("granted_by");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["customer_id", "warehouse_id"]).name("customer_warehouse_access_uk_customer_warehouse");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_customer_warehouse_access_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_cwa_customer").cascade_on_delete();
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_cwa_warehouse");
            table.index(["customer_id"]).name("idx_cwa_customer");
            table.index(["warehouse_id"]).name("idx_cwa_warehouse");
            table.index(["company_id"]).name("fk_customer_warehouse_access_company");
        })
        .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_warehouses_name_trgm ON warehouses USING gin (name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_warehouses_code_trgm ON warehouses USING gin (code gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_sm_warehouse_created ON stock_movements (warehouse_id, created_at DESC)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_sm_product_created ON stock_movements (product_id, created_at DESC)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_ws_product_quantity ON warehouse_stock (product_id, quantity)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_ws_warehouse_quantity ON warehouse_stock (warehouse_id, quantity)").statement().await?;
    Ok(())
}
