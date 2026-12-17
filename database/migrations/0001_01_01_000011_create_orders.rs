use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.uuid("id");
            table.string("order_number").length(20);
            table.uuid("customer_id");
            table.string("customer_name").length(200);
            table.string("customer_rif").length(50);
            table.uuid("created_by").nullable();
            table.string("created_by_name").length(200).nullable();
            table.string("status").length(20).default("PENDING");
            table.date("delivery_date").nullable();
            table.string("notes").length(1000).nullable();
            table.decimal("subtotal", 15, 2).default("0.00");
            table.uuid("invoice_id").nullable();
            table.string("invoice_number").length(20).nullable();
            table.timestamp("cancelled_at").nullable();
            table.string("cancelled_reason").length(500).nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.unique(["order_number"]).name("orders_order_number");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_orders_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_orders_customer");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["order_number"]).name("idx_orders_order_number");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["customer_id"]).name("idx_orders_customer_id");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["created_by"]).name("idx_orders_created_by");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["status"]).name("idx_orders_status");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["delivery_date"]).name("idx_orders_delivery_date");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["created_at"]).name("idx_orders_created_at");
        })
        .await?;
    tx.schema()
        .alter("orders", |table| {
            table.index(["company_id"]).name("fk_orders_company");
        })
        .await?;
    tx.schema()
        .create("order_lines", |table| {
            table.uuid("id");
            table.uuid("order_id");
            table.uuid("product_id");
            table.string("product_name").length(200);
            table.string("product_code").length(50);
            table.decimal("quantity", 15, 4);
            table.decimal("unit_price", 15, 2);
            table.decimal("line_total", 15, 2);
            table.boolean("sell_by_lot").default(false);
            table.string("lot_type").length(20).nullable();
            table.integer("units_per_lot").nullable();
            table.decimal("base_quantity", 15, 4).default("1.0000");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_lines_company");
            table.foreign(["order_id"]).references("orders", ["id"]).name("fk_order_lines_order");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_order_lines_product");
        })
        .await?;
    tx.schema()
        .alter("order_lines", |table| {
            table.index(["order_id"]).name("idx_order_lines_order_id");
        })
        .await?;
    tx.schema()
        .alter("order_lines", |table| {
            table.index(["product_id"]).name("idx_order_lines_product_id");
        })
        .await?;
    tx.schema()
        .alter("order_lines", |table| {
            table.index(["company_id"]).name("fk_order_lines_company");
        })
        .await?;
    tx.schema()
        .create("order_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("order_number_sequence", |table| {
            table.index(["company_id"]).name("fk_order_number_sequence_company");
        })
        .await?;
    tx.schema()
        .create("order_line_allocations", |table| {
            table.uuid("id");
            table.uuid("order_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["order_line_id"]).references("order_lines", ["id"]).name("fk_ola_order_line").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_line_allocations_company");
        })
        .await?;
    tx.schema()
        .alter("order_line_allocations", |table| {
            table.index(["order_line_id"]).name("fk_ola_order_line");
        })
        .await?;
    tx.schema()
        .alter("order_line_allocations", |table| {
            table.index(["company_id"]).name("fk_order_line_allocations_company");
        })
        .await?;
    tx.schema()
        .create("order_line_category_snapshots", |table| {
            table.uuid("order_line_id");
            table.uuid("category_id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["order_line_id"]);
            table.foreign(["order_line_id"]).references("order_lines", ["id"]).name("fk_order_line_category_snapshot_line").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_order_line_category_snapshots_company");
        })
        .await?;
    tx.schema()
        .alter("order_line_category_snapshots", |table| {
            table.index(["category_id"]).name("idx_order_line_category_snapshot_category");
        })
        .await?;
    tx.schema()
        .alter("order_line_category_snapshots", |table| {
            table.index(["company_id"]).name("fk_order_line_category_snapshots_company");
        })
        .await?;
    Ok(())
}
