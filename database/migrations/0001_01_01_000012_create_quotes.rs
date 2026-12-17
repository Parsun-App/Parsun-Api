use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("quotes", |table| {
            table.uuid("id");
            table.string("quote_number").length(20);
            table.uuid("customer_id");
            table.string("customer_name").length(200);
            table.string("customer_rif").length(50);
            table.uuid("created_by").nullable();
            table.string("created_by_name").length(200).nullable();
            table.string("status").length(20).default("DRAFT");
            table.date("expiry_date").nullable();
            table.string("notes").length(1000).nullable();
            table.decimal("subtotal", 15, 2).default("0.00");
            table.uuid("order_id").nullable();
            table.string("order_number").length(20).nullable();
            table.uuid("invoice_id").nullable();
            table.string("invoice_number").length(20).nullable();
            table.timestamp("cancelled_at").nullable();
            table.string("cancelled_reason").length(500).nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.unique(["quote_number"]).name("quotes_quote_number");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_quotes_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_quotes_customer");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["quote_number"]).name("idx_quotes_quote_number");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["customer_id"]).name("idx_quotes_customer_id");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["created_by"]).name("idx_quotes_created_by");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["status"]).name("idx_quotes_status");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["expiry_date"]).name("idx_quotes_expiry_date");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["created_at"]).name("idx_quotes_created_at");
        })
        .await?;
    tx.schema()
        .alter("quotes", |table| {
            table.index(["company_id"]).name("fk_quotes_company");
        })
        .await?;
    tx.schema()
        .create("quote_lines", |table| {
            table.uuid("id");
            table.uuid("quote_id");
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
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_quote_lines_company");
            table.foreign(["quote_id"]).references("quotes", ["id"]).name("fk_quote_lines_quote");
        })
        .await?;
    tx.schema()
        .alter("quote_lines", |table| {
            table.index(["quote_id"]).name("idx_quote_lines_quote_id");
        })
        .await?;
    tx.schema()
        .alter("quote_lines", |table| {
            table.index(["product_id"]).name("idx_quote_lines_product_id");
        })
        .await?;
    tx.schema()
        .alter("quote_lines", |table| {
            table.index(["company_id"]).name("fk_quote_lines_company");
        })
        .await?;
    tx.schema()
        .create("quote_allocations", |table| {
            table.uuid("id");
            table.uuid("quote_id");
            table.uuid("quote_line_id");
            table.uuid("product_id");
            table.uuid("warehouse_id");
            table.string("warehouse_name").length(200);
            table.decimal("allocated_quantity", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_quote_allocations_company");
            table.foreign(["quote_id"]).references("quotes", ["id"]).name("fk_quote_allocations_quote");
            table.foreign(["quote_line_id"]).references("quote_lines", ["id"]).name("fk_quote_allocations_quote_line").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("quote_allocations", |table| {
            table.index(["quote_id"]).name("idx_quote_allocations_quote_id");
        })
        .await?;
    tx.schema()
        .alter("quote_allocations", |table| {
            table.index(["quote_line_id"]).name("idx_quote_allocations_quote_line_id");
        })
        .await?;
    tx.schema()
        .alter("quote_allocations", |table| {
            table.index(["warehouse_id"]).name("idx_quote_allocations_warehouse_id");
        })
        .await?;
    tx.schema()
        .alter("quote_allocations", |table| {
            table.index(["product_id"]).name("idx_quote_allocations_product_id");
        })
        .await?;
    tx.schema()
        .alter("quote_allocations", |table| {
            table.index(["company_id"]).name("fk_quote_allocations_company");
        })
        .await?;
    tx.schema()
        .create("quote_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_quote_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("quote_number_sequence", |table| {
            table.index(["company_id"]).name("fk_quote_number_sequence_company");
        })
        .await?;
    tx.schema()
        .create("quote_line_category_snapshots", |table| {
            table.uuid("quote_line_id");
            table.uuid("category_id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["quote_line_id"]);
            table.foreign(["quote_line_id"]).references("quote_lines", ["id"]).name("fk_quote_line_category_snapshot_line").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_quote_line_category_snapshots_company");
        })
        .await?;
    tx.schema()
        .alter("quote_line_category_snapshots", |table| {
            table.index(["category_id"]).name("idx_quote_line_category_snapshot_category");
        })
        .await?;
    tx.schema()
        .alter("quote_line_category_snapshots", |table| {
            table.index(["company_id"]).name("fk_quote_line_category_snapshots_company");
        })
        .await?;
    Ok(())
}
