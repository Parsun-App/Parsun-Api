use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {


    tx.schema()
        .create("purchases", |table| {
            table.uuid("id");
            table.string("purchase_number").length(20);
            table.uuid("supplier_id");
            table.string("supplier_name").length(200).nullable();
            table.string("supplier_rif").length(50).nullable();
            table.uuid("created_by").nullable();
            table.string("created_by_name").length(200).nullable();
            table.string("status").length(30).default("DRAFT");
            table.string("payment_type").length(20).nullable();
            table.string("notes").length(1000).nullable();
            table.decimal("subtotal", 15, 2).default("0.00");
            table.decimal("returned_total", 15, 2).default("0.00");
            table.string("return_status").length(20).nullable();
            table.date("issue_date");
            table.date("due_date");
            table.timestamp("confirmed_at").nullable();
            table.timestamp("cancelled_at").nullable();
            table.string("cancelled_reason").length(500).nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.unique(["purchase_number"]).name("purchases_purchase_number");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchases_company");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_purchases_supplier");
            table.index(["purchase_number"]).name("idx_purchases_number");
            table.index(["supplier_id"]).name("idx_purchases_supplier");
            table.index(["created_by"]).name("idx_purchases_created_by");
            table.index(["status"]).name("idx_purchases_status");
            table.index(["created_at"]).name("idx_purchases_created_at");
            table.index(["company_id"]).name("fk_purchases_company");
        })
        .await?;

    tx.schema()
        .create("purchase_lines", |table| {
            table.uuid("id");
            table.uuid("purchase_id");
            table.uuid("product_id");
            table.string("product_name").length(200).nullable();
            table.string("product_code").length(50).nullable();
            table.decimal("quantity", 15, 4);
            table.decimal("unit_cost", 15, 2);
            table.decimal("line_total", 15, 2).nullable();
            table.boolean("sell_by_lot").default(false);
            table.string("lot_type").length(20).nullable();
            table.integer("units_per_lot").nullable();
            table.decimal("base_quantity", 15, 4).default("1.0000");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_lines_company");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_purchase_lines_product");
            table.foreign(["purchase_id"]).references("purchases", ["id"]).name("fk_purchase_lines_purchase").cascade_on_delete();
            table.index(["purchase_id"]).name("idx_purchase_lines_purchase");
            table.index(["product_id"]).name("idx_purchase_lines_product");
            table.index(["company_id"]).name("fk_purchase_lines_company");
        })
        .await?;

    tx.schema()
        .create("purchase_line_allocations", |table| {
            table.uuid("id");
            table.uuid("purchase_line_id");
            table.uuid("warehouse_id");
            table.decimal("quantity", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["purchase_line_id"]).references("purchase_lines", ["id"]).name("fk_pla_line").cascade_on_delete();
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_pla_warehouse");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_line_allocations_company");
            table.index(["purchase_line_id"]).name("idx_pla_line");
            table.index(["warehouse_id"]).name("idx_pla_warehouse");
            table.index(["company_id"]).name("fk_purchase_line_allocations_company");
        })
        .await?;

    tx.schema()
        .create("purchase_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_number_sequence_company");
            table.index(["company_id"]).name("fk_purchase_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("supplier_payments", |table| {
            table.uuid("id");
            table.string("payment_number").length(20);
            table.uuid("supplier_id");
            table.decimal("amount", 15, 2);
            table.uuid("payment_method_id").nullable();
            table.string("source").length(20).default("PAYMENT_METHOD");
            table.string("reference_number").length(100).nullable();
            table.date("payment_date");
            table.string("notes").length(1000).nullable();
            table.string("voucher_path").length(500).nullable();
            table.string("status").length(20).default("PENDING");
            table.decimal("applied_amount", 15, 2).default("0.00");
            table.uuid("created_by").nullable();
            table.string("created_by_name").length(200).nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.string("cancelled_reason").length(500).nullable();
            table.uuid("verified_by").nullable();
            table.string("verified_by_name").length(200).nullable();
            table.timestamp("verified_at").nullable();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["payment_number"]).name("supplier_payments_payment_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_payments_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_supplier_payments_created_by");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_supplier_payments_supplier");
            table.foreign(["payment_method_id"]).references("payment_methods", ["id"]).name("fk_supplier_payments_payment_method").null_on_delete();
            table.index(["payment_number"]).name("idx_supplier_payments_payment_number");
            table.index(["supplier_id"]).name("idx_supplier_payments_supplier_id");
            table.index(["status"]).name("idx_supplier_payments_status");
            table.index(["payment_date"]).name("idx_supplier_payments_payment_date");
            table.index(["created_at"]).name("idx_supplier_payments_created_at");
            table.index(["payment_method_id"]).name("fk_supplier_payments_payment_method");
            table.index(["created_by"]).name("fk_supplier_payments_created_by");
            table.index(["company_id"]).name("fk_supplier_payments_company");
        })
        .await?;

    tx.schema()
        .create("supplier_payment_allocations", |table| {
            table.uuid("id");
            table.uuid("payment_id");
            table.uuid("purchase_id");
            table.decimal("allocated_amount", 15, 2);
            table.timestamp("created_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_payment_allocations_company");
            table.foreign(["purchase_id"]).references("purchases", ["id"]).name("fk_supplier_payment_allocations_purchase");
            table.foreign(["payment_id"]).references("supplier_payments", ["id"]).name("fk_supplier_payment_allocations_payment").cascade_on_delete();
            table.index(["payment_id"]).name("idx_supplier_payment_allocations_payment_id");
            table.index(["purchase_id"]).name("idx_supplier_payment_allocations_purchase_id");
            table.index(["company_id"]).name("fk_supplier_payment_allocations_company");
        })
        .await?;

    tx.schema()
        .create("supplier_payment_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_payment_number_sequence_company");
            table.index(["company_id"]).name("fk_supplier_payment_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("purchase_returns", |table| {
            table.uuid("id");
            table.string("return_number").length(20);
            table.uuid("purchase_id");
            table.uuid("supplier_id");
            table.string("return_type").length(20);
            table.string("reason").length(500);
            table.decimal("total", 15, 2).default("0.00");
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["return_number"]).name("purchase_returns_return_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_returns_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_purchase_returns_created_by");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_purchase_returns_supplier");
            table.foreign(["purchase_id"]).references("purchases", ["id"]).name("fk_purchase_returns_purchase");
            table.index(["return_number"]).name("idx_purchase_returns_return_number");
            table.index(["purchase_id"]).name("idx_purchase_returns_purchase_id");
            table.index(["supplier_id"]).name("idx_purchase_returns_supplier_id");
            table.index(["return_type"]).name("idx_purchase_returns_return_type");
            table.index(["created_at"]).name("idx_purchase_returns_created_at");
            table.index(["created_by"]).name("fk_purchase_returns_created_by");
            table.index(["company_id"]).name("fk_purchase_returns_company");
        })
        .await?;

    tx.schema()
        .create("purchase_return_lines", |table| {
            table.uuid("id");
            table.uuid("return_id");
            table.uuid("purchase_line_id");
            table.uuid("product_id");
            table.decimal("quantity", 15, 4);
            table.decimal("unit_cost", 15, 2);
            table.decimal("line_total", 15, 2);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_return_lines_company");
            table.foreign(["purchase_line_id"]).references("purchase_lines", ["id"]).name("fk_purchase_return_lines_purchase_line");
            table.foreign(["product_id"]).references("products", ["id"]).name("fk_purchase_return_lines_product");
            table.foreign(["return_id"]).references("purchase_returns", ["id"]).name("fk_purchase_return_lines_return").cascade_on_delete();
            table.index(["return_id"]).name("idx_purchase_return_lines_return_id");
            table.index(["product_id"]).name("idx_purchase_return_lines_product_id");
            table.index(["purchase_line_id"]).name("fk_purchase_return_lines_purchase_line");
            table.index(["company_id"]).name("fk_purchase_return_lines_company");
        })
        .await?;

    tx.schema()
        .create("purchase_return_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_return_number_sequence_company");
            table.index(["company_id"]).name("fk_purchase_return_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("purchase_credit_notes", |table| {
            table.uuid("id");
            table.string("note_number").length(20);
            table.uuid("supplier_id");
            table.uuid("purchase_id");
            table.decimal("amount", 15, 2);
            table.string("reason").length(500);
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["note_number"]).name("purchase_credit_notes_note_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_credit_notes_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_purchase_credit_notes_created_by");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_purchase_credit_notes_supplier");
            table.foreign(["purchase_id"]).references("purchases", ["id"]).name("fk_purchase_credit_notes_purchase");
            table.index(["note_number"]).name("idx_purchase_credit_notes_note_number");
            table.index(["supplier_id"]).name("idx_purchase_credit_notes_supplier_id");
            table.index(["purchase_id"]).name("idx_purchase_credit_notes_purchase_id");
            table.index(["created_at"]).name("idx_purchase_credit_notes_created_at");
            table.index(["created_by"]).name("fk_purchase_credit_notes_created_by");
            table.index(["company_id"]).name("fk_purchase_credit_notes_company");
        })
        .await?;

    tx.schema()
        .create("purchase_credit_note_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_credit_note_number_sequence_company");
            table.index(["company_id"]).name("fk_purchase_credit_note_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("purchase_debit_notes", |table| {
            table.uuid("id");
            table.string("note_number").length(20);
            table.uuid("supplier_id");
            table.uuid("purchase_id");
            table.decimal("amount", 15, 2);
            table.string("reason").length(500);
            table.uuid("created_by");
            table.string("created_by_name").length(200);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["note_number"]).name("purchase_debit_notes_note_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_debit_notes_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_purchase_debit_notes_created_by");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_purchase_debit_notes_supplier");
            table.foreign(["purchase_id"]).references("purchases", ["id"]).name("fk_purchase_debit_notes_purchase");
            table.index(["note_number"]).name("idx_purchase_debit_notes_note_number");
            table.index(["supplier_id"]).name("idx_purchase_debit_notes_supplier_id");
            table.index(["purchase_id"]).name("idx_purchase_debit_notes_purchase_id");
            table.index(["created_at"]).name("idx_purchase_debit_notes_created_at");
            table.index(["created_by"]).name("fk_purchase_debit_notes_created_by");
            table.index(["company_id"]).name("fk_purchase_debit_notes_company");
        })
        .await?;

    tx.schema()
        .create("purchase_debit_note_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_purchase_debit_note_number_sequence_company");
            table.index(["company_id"]).name("fk_purchase_debit_note_number_sequence_company");
        })
        .await?;

    tx.schema()
        .create("purchase_return_line_allocations", |table| {
            table.uuid("id");
            table.uuid("purchase_return_line_id");
            table.uuid("warehouse_id");
            table.decimal("allocated", 15, 4);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_prla_company");
            table
            .foreign(["purchase_return_line_id"])
            .references("purchase_return_lines", ["id"])
            .name("fk_prla_line")
            .cascade_on_delete();
            table.foreign(["warehouse_id"]).references("warehouses", ["id"]).name("fk_prla_warehouse");
            table.index(["purchase_return_line_id"]).name("idx_prla_line");
            table.index(["warehouse_id"]).name("idx_prla_warehouse");
            table.index(["company_id"]).name("fk_prla_company");
        })
        .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_purchases_number_trgm ON purchases USING gin (purchase_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_supplier_payments_number_trgm ON supplier_payments USING gin (payment_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_purchase_returns_number_trgm ON purchase_returns USING gin (return_number gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_supplier_payments_supplier_created ON supplier_payments (supplier_id, created_at DESC)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_pla_warehouse_line ON purchase_line_allocations (warehouse_id, purchase_line_id)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_prla_warehouse_line ON purchase_return_line_allocations (warehouse_id, purchase_return_line_id)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_pl_product_purchase ON purchase_lines (product_id, purchase_id)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_prl_product_line ON purchase_return_lines (product_id, purchase_line_id)").statement().await?;
    Ok(())
}
