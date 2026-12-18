use laravel::db::{Transaction, col};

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
            table.index(["order_number"]).name("idx_orders_order_number");
            table.index(["customer_id"]).name("idx_orders_customer_id");
            table.index(["created_by"]).name("idx_orders_created_by");
            table.index(["status"]).name("idx_orders_status");
            table.index(["delivery_date"]).name("idx_orders_delivery_date");
            table.index(["created_at"]).name("idx_orders_created_at");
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
            table.index(["order_id"]).name("idx_order_lines_order_id");
            table.index(["product_id"]).name("idx_order_lines_product_id");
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
            table.index(["order_line_id"]).name("fk_ola_order_line");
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
            table.index(["category_id"]).name("idx_order_line_category_snapshot_category");
            table.index(["company_id"]).name("fk_order_line_category_snapshots_company");
        })
        .await?;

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
            table.index(["quote_number"]).name("idx_quotes_quote_number");
            table.index(["customer_id"]).name("idx_quotes_customer_id");
            table.index(["created_by"]).name("idx_quotes_created_by");
            table.index(["status"]).name("idx_quotes_status");
            table.index(["expiry_date"]).name("idx_quotes_expiry_date");
            table.index(["created_at"]).name("idx_quotes_created_at");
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
            table.index(["quote_id"]).name("idx_quote_lines_quote_id");
            table.index(["product_id"]).name("idx_quote_lines_product_id");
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
            table.index(["quote_id"]).name("idx_quote_allocations_quote_id");
            table.index(["quote_line_id"]).name("idx_quote_allocations_quote_line_id");
            table.index(["warehouse_id"]).name("idx_quote_allocations_warehouse_id");
            table.index(["product_id"]).name("idx_quote_allocations_product_id");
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
            table.index(["category_id"]).name("idx_quote_line_category_snapshot_category");
            table.index(["company_id"]).name("fk_quote_line_category_snapshots_company");
        })
        .await?;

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
            table.index(["invoice_number"]).name("idx_invoices_invoice_number");
            table.index(["order_id"]).name("idx_invoices_order_id");
            table.index(["customer_id"]).name("idx_invoices_customer_id");
            table.index(["created_by"]).name("idx_invoices_created_by");
            table.index(["status"]).name("idx_invoices_status");
            table.index(["created_at"]).name("idx_invoices_created_at");
            table.index(["company_id"]).name("fk_invoices_company");
            table.index(["customer_id", "status", "created_at"]).name("idx_invoices_customer_status_created");
            table.index(["status", "created_at"]).name("idx_invoices_status_created");
            table.index(["status", "due_date"]).name("idx_invoices_status_due");
            table.index(["status", "issue_date"]).name("idx_invoices_status_issue_date");
            table.index(["issue_date"]).name("idx_invoices_issue_date");
            table.index(["customer_id", "status", "issue_date"]).name("idx_invoices_customer_status_issue_date");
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
            table.index(["invoice_id"]).name("idx_invoice_lines_invoice_id");
            table.index(["product_id"]).name("idx_invoice_lines_product_id");
            table.index(["company_id"]).name("fk_invoice_lines_company");
            table.index(["product_id", "invoice_id"]).name("idx_invoice_lines_product_invoice");
        })
        .await?;

    tx.schema()
        .create("invoice_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_invoice_number_sequence_company");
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
            table.index(["invoice_line_id"]).name("idx_ila_invoice_line_id");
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
            table.index(["order_id"]).name("fk_invoice_order_links_order");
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
            table.index(["quote_id"]).name("fk_invoice_quote_links_quote");
            table.index(["company_id"]).name("fk_invoice_quote_links_company");
        })
        .await?;

    tx.schema()
        .create("returns", |table| {
            table.uuid("id");
            table.string("return_number").length(20);
            table.uuid("invoice_id");
            table.uuid("customer_id");
            table.string("return_type").length(20);
            table.string("reason").length(500);
            table.decimal("total", 15, 2).default("0.00");
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.unique(["return_number"]).name("returns_return_number");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_returns_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_returns_created_by");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_returns_customer");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_returns_invoice");
            table.index(["return_number"]).name("idx_returns_return_number");
            table.index(["invoice_id"]).name("idx_returns_invoice_id");
            table.index(["customer_id"]).name("idx_returns_customer_id");
            table.index(["return_type"]).name("idx_returns_return_type");
            table.index(["created_at"]).name("idx_returns_created_at");
            table.index(["created_by"]).name("fk_returns_created_by");
            table.index(["company_id"]).name("fk_returns_company");
        })
        .await?;

    tx.schema()
        .create("return_lines", |table| {
            table.uuid("id");
            table.uuid("return_id");
            table.uuid("invoice_line_id");
            table.uuid("product_id");
            table.decimal("quantity", 15, 4);
            table.decimal("unit_price", 15, 2);
            table.decimal("line_total", 15, 2);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_lines_company");
            table.foreign(["invoice_line_id"]).references("invoice_lines", ["id"]).name("fk_return_lines_invoice_line");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_return_lines_product");
            table.foreign(["return_id"]).references("returns", ["id"]).name("fk_return_lines_return").cascade_on_delete();
            table.index(["return_id"]).name("idx_return_lines_return_id");
            table.index(["product_id"]).name("idx_return_lines_product_id");
            table.index(["invoice_line_id"]).name("fk_return_lines_invoice_line");
            table.index(["company_id"]).name("fk_return_lines_company");
        })
        .await?;

    tx.schema()
        .create("return_line_allocations", |table| {
            table.uuid("id");
            table.uuid("return_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_line_allocations_company");
            table.foreign(["return_line_id"]).references("return_lines", ["id"]).name("fk_rla_return_line").cascade_on_delete();
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_rla_warehouse");
            table.index(["return_line_id"]).name("fk_rla_return_line");
            table.index(["warehouse_id"]).name("fk_rla_warehouse");
            table.index(["company_id"]).name("fk_return_line_allocations_company");
        })
        .await?;

    tx.schema()
        .create("return_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_number_sequence_company");
            table.index(["company_id"]).name("fk_return_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("return_cancelled_allocations", |table| {
            table.uuid("id");
            table.uuid("return_id");
            table.uuid("payment_id");
            table.uuid("invoice_id");
            table.decimal("amount", 15, 2);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_return_cancelled_allocations_company");
            table.foreign(["return_id"]).references("returns", ["id"]).name("fk_return_cancelled_allocations_return").cascade_on_delete();
            table.index(["return_id"]).name("fk_return_cancelled_allocations_return");
            table.index(["company_id"]).name("fk_return_cancelled_allocations_company");
        })
        .await?;

    tx.schema()
        .create("credit_notes", |table| {
            table.uuid("id");
            table.string("note_number").length(20);
            table.uuid("customer_id");
            table.uuid("invoice_id");
            table.decimal("amount", 15, 2);
            table.string("reason").length(500);
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["note_number"]).name("credit_notes_note_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_credit_notes_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_credit_notes_created_by");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_credit_notes_customer");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_credit_notes_invoice");
            table.index(["note_number"]).name("idx_credit_notes_note_number");
            table.index(["customer_id"]).name("idx_credit_notes_customer_id");
            table.index(["invoice_id"]).name("idx_credit_notes_invoice_id");
            table.index(["created_at"]).name("idx_credit_notes_created_at");
            table.index(["created_by"]).name("fk_credit_notes_created_by");
            table.index(["company_id"]).name("fk_credit_notes_company");
        })
        .await?;

    tx.schema()
        .create("credit_note_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_credit_note_number_sequence_company");
            table.index(["company_id"]).name("fk_credit_note_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("debit_notes", |table| {
            table.uuid("id");
            table.string("note_number").length(20);
            table.uuid("customer_id");
            table.uuid("invoice_id");
            table.decimal("amount", 15, 2);
            table.string("reason").length(500);
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["note_number"]).name("debit_notes_note_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_debit_notes_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_debit_notes_created_by");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_debit_notes_customer");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_debit_notes_invoice");
            table.index(["note_number"]).name("idx_debit_notes_note_number");
            table.index(["customer_id"]).name("idx_debit_notes_customer_id");
            table.index(["invoice_id"]).name("idx_debit_notes_invoice_id");
            table.index(["created_at"]).name("idx_debit_notes_created_at");
            table.index(["created_by"]).name("fk_debit_notes_created_by");
            table.index(["company_id"]).name("fk_debit_notes_company");
        })
        .await?;

    tx.schema()
        .create("debit_note_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_debit_note_number_sequence_company");
            table.index(["company_id"]).name("fk_debit_note_number_sequence_company");
        })
        .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_invoices_number_trgm ON invoices USING gin (invoice_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_invoices_customer_name_trgm ON invoices USING gin (customer_name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_orders_number_trgm ON orders USING gin (order_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_orders_customer_name_trgm ON orders USING gin (customer_name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_quotes_number_trgm ON quotes USING gin (quote_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_quotes_customer_name_trgm ON quotes USING gin (customer_name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_invoices_customer_rif_trgm ON invoices USING gin (customer_rif gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_quotes_customer_rif_trgm ON quotes USING gin (customer_rif gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_returns_number_trgm ON returns USING gin (return_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_credit_notes_number_trgm ON credit_notes USING gin (note_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_debit_notes_number_trgm ON debit_notes USING gin (note_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_invoices_customer_created ON invoices (customer_id, created_at DESC)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_orders_customer_created ON orders (customer_id, created_at DESC)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_quotes_customer_created ON quotes (customer_id, created_at DESC)").statement().await?;
    Ok(())
}
