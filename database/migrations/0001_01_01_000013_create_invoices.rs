use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("invoices", |table| {
            table.uuid("id");
            table.string("invoice_number").length(20);
            table.uuid("order_id").nullable();
            table.string("order_number").length(20).nullable();
            table.uuid("customer_id");
            table.string("customer_name").length(200);
            table.string("customer_rif").length(50);
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.string("status").length(30).default("DRAFT");
            table.string("payment_type").length(20).nullable();
            table.string("notes").length(1000).nullable();
            table.decimal("subtotal", 15, 2).default("0.00");
            table.timestamp("cancelled_at").nullable();
            table.string("cancelled_reason").length(500).nullable();
            table.decimal("returned_total", 15, 2).default("0.00");
            table.string("return_status").length(20).nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.date("issue_date");
            table.date("due_date");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.unique(["invoice_number"]).name("invoices_invoice_number");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoices_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_invoices_customer");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["invoice_number"]).name("idx_invoices_invoice_number");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["order_id"]).name("idx_invoices_order_id");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["customer_id"]).name("idx_invoices_customer_id");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["created_by"]).name("idx_invoices_created_by");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["status"]).name("idx_invoices_status");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["created_at"]).name("idx_invoices_created_at");
        })
        .await?;
    tx.schema()
        .alter("invoices", |table| {
            table.index(["company_id"]).name("fk_invoices_company");
        })
        .await?;
    tx.schema()
        .create("invoice_lines", |table| {
            table.uuid("id");
            table.uuid("invoice_id");
            table.uuid("product_id");
            table.string("product_name").length(200);
            table.string("product_code").length(50);
            table.decimal("quantity", 15, 4);
            table.decimal("returned_quantity", 15, 4).default("0.0000");
            table.decimal("unit_price", 15, 2);
            table.decimal("line_total", 15, 2);
            table.boolean("sell_by_lot").default(false);
            table.string("lot_type").length(20).nullable();
            table.integer("units_per_lot").nullable();
            table.decimal("base_quantity", 15, 4).default("1.0000");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoice_lines_company");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_invoice_lines_invoice");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_invoice_lines_product");
        })
        .await?;
    tx.schema()
        .alter("invoice_lines", |table| {
            table.index(["invoice_id"]).name("idx_invoice_lines_invoice_id");
        })
        .await?;
    tx.schema()
        .alter("invoice_lines", |table| {
            table.index(["product_id"]).name("idx_invoice_lines_product_id");
        })
        .await?;
    tx.schema()
        .alter("invoice_lines", |table| {
            table.index(["company_id"]).name("fk_invoice_lines_company");
        })
        .await?;
    tx.schema()
        .create("invoice_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoice_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("invoice_number_sequence", |table| {
            table.index(["company_id"]).name("fk_invoice_number_sequence_company");
        })
        .await?;
    tx.schema()
        .create("invoice_line_allocations", |table| {
            table.uuid("id");
            table.uuid("invoice_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["invoice_line_id"]).references("invoice_lines", ["id"]).name("fk_ila_invoice_line").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoice_line_allocations_company");
        })
        .await?;
    tx.schema()
        .alter("invoice_line_allocations", |table| {
            table.index(["invoice_line_id"]).name("idx_ila_invoice_line_id");
        })
        .await?;
    tx.schema()
        .alter("invoice_line_allocations", |table| {
            table.index(["company_id"]).name("fk_invoice_line_allocations_company");
        })
        .await?;
    tx.schema()
        .create("invoice_order_links", |table| {
            table.uuid("invoice_id");
            table.uuid("order_id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["invoice_id", "order_id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoice_order_links_company");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_invoice_order_links_invoice").cascade_on_delete();
            table.foreign(["order_id"]).references("orders", ["id"]).name("fk_invoice_order_links_order");
        })
        .await?;
    tx.schema()
        .alter("invoice_order_links", |table| {
            table.index(["order_id"]).name("fk_invoice_order_links_order");
        })
        .await?;
    tx.schema()
        .alter("invoice_order_links", |table| {
            table.index(["company_id"]).name("fk_invoice_order_links_company");
        })
        .await?;
    tx.schema()
        .create("invoice_quote_links", |table| {
            table.uuid("invoice_id");
            table.uuid("quote_id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["invoice_id", "quote_id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoice_quote_links_company");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_invoice_quote_links_invoice").cascade_on_delete();
            table.foreign(["quote_id"]).references("quotes", ["id"]).name("fk_invoice_quote_links_quote");
        })
        .await?;
    tx.schema()
        .alter("invoice_quote_links", |table| {
            table.index(["quote_id"]).name("fk_invoice_quote_links_quote");
        })
        .await?;
    tx.schema()
        .alter("invoice_quote_links", |table| {
            table.index(["company_id"]).name("fk_invoice_quote_links_company");
        })
        .await?;
    Ok(())
}
