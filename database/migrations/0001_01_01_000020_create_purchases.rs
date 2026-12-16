use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("-- Purchases: purchases, lines, allocations, supplier payments, returns and notes.
CREATE TABLE purchases (
id uuid NOT NULL,
purchase_number varchar(20) NOT NULL,
supplier_id uuid NOT NULL,
supplier_name varchar(200) DEFAULT NULL,
supplier_rif varchar(50) DEFAULT NULL,
created_by uuid DEFAULT NULL,
created_by_name varchar(200) DEFAULT NULL,
status varchar(30) NOT NULL DEFAULT 'DRAFT',
payment_type varchar(20) DEFAULT NULL,
notes varchar(1000) DEFAULT NULL,
subtotal decimal(15,2) NOT NULL DEFAULT '0.00',
returned_total decimal(15,2) NOT NULL DEFAULT '0.00',
return_status varchar(20) DEFAULT NULL,
issue_date date NOT NULL,
due_date date NOT NULL,
confirmed_at timestamp NULL DEFAULT NULL,
cancelled_at timestamp NULL DEFAULT NULL,
cancelled_reason varchar(500) DEFAULT NULL,
created_at timestamp NOT NULL,
updated_at timestamp NOT NULL,
company_id uuid NOT NULL DEFAULT '92000000-0000-0000-0000-000000000001',
PRIMARY KEY (id),
CONSTRAINT purchases_purchase_number UNIQUE (purchase_number),
CONSTRAINT fk_purchases_company FOREIGN KEY (company_id) REFERENCES companies (id),
CONSTRAINT fk_purchases_supplier FOREIGN KEY (supplier_id) REFERENCES suppliers (id)
)").statement().await?;
    tx.schema()
        .alter("purchases", |table| {
            table.index(["purchase_number"]).name("idx_purchases_number");
        })
        .await?;
    tx.schema()
        .alter("purchases", |table| {
            table.index(["supplier_id"]).name("idx_purchases_supplier");
        })
        .await?;
    tx.schema()
        .alter("purchases", |table| {
            table.index(["created_by"]).name("idx_purchases_created_by");
        })
        .await?;
    tx.schema()
        .alter("purchases", |table| {
            table.index(["status"]).name("idx_purchases_status");
        })
        .await?;
    tx.schema()
        .alter("purchases", |table| {
            table.index(["created_at"]).name("idx_purchases_created_at");
        })
        .await?;
    tx.schema()
        .alter("purchases", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_lines", |table| {
            table.index(["purchase_id"]).name("idx_purchase_lines_purchase");
        })
        .await?;
    tx.schema()
        .alter("purchase_lines", |table| {
            table.index(["product_id"]).name("idx_purchase_lines_product");
        })
        .await?;
    tx.schema()
        .alter("purchase_lines", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_line_allocations", |table| {
            table.index(["purchase_line_id"]).name("idx_pla_line");
        })
        .await?;
    tx.schema()
        .alter("purchase_line_allocations", |table| {
            table.index(["warehouse_id"]).name("idx_pla_warehouse");
        })
        .await?;
    tx.schema()
        .alter("purchase_line_allocations", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_number_sequence", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["payment_number"]).name("idx_supplier_payments_payment_number");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["supplier_id"]).name("idx_supplier_payments_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["status"]).name("idx_supplier_payments_status");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["payment_date"]).name("idx_supplier_payments_payment_date");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["created_at"]).name("idx_supplier_payments_created_at");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["payment_method_id"]).name("fk_supplier_payments_payment_method");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
            table.index(["created_by"]).name("fk_supplier_payments_created_by");
        })
        .await?;
    tx.schema()
        .alter("supplier_payments", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("supplier_payment_allocations", |table| {
            table.index(["payment_id"]).name("idx_supplier_payment_allocations_payment_id");
        })
        .await?;
    tx.schema()
        .alter("supplier_payment_allocations", |table| {
            table.index(["purchase_id"]).name("idx_supplier_payment_allocations_purchase_id");
        })
        .await?;
    tx.schema()
        .alter("supplier_payment_allocations", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("supplier_payment_number_sequence", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
            table.index(["return_number"]).name("idx_purchase_returns_return_number");
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
            table.index(["purchase_id"]).name("idx_purchase_returns_purchase_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
            table.index(["supplier_id"]).name("idx_purchase_returns_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
            table.index(["return_type"]).name("idx_purchase_returns_return_type");
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
            table.index(["created_at"]).name("idx_purchase_returns_created_at");
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
            table.index(["created_by"]).name("fk_purchase_returns_created_by");
        })
        .await?;
    tx.schema()
        .alter("purchase_returns", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_return_lines", |table| {
            table.index(["return_id"]).name("idx_purchase_return_lines_return_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_return_lines", |table| {
            table.index(["product_id"]).name("idx_purchase_return_lines_product_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_return_lines", |table| {
            table.index(["purchase_line_id"]).name("fk_purchase_return_lines_purchase_line");
        })
        .await?;
    tx.schema()
        .alter("purchase_return_lines", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_return_number_sequence", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_notes", |table| {
            table.index(["note_number"]).name("idx_purchase_credit_notes_note_number");
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_notes", |table| {
            table.index(["supplier_id"]).name("idx_purchase_credit_notes_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_notes", |table| {
            table.index(["purchase_id"]).name("idx_purchase_credit_notes_purchase_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_notes", |table| {
            table.index(["created_at"]).name("idx_purchase_credit_notes_created_at");
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_notes", |table| {
            table.index(["created_by"]).name("fk_purchase_credit_notes_created_by");
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_notes", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_credit_note_number_sequence", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_notes", |table| {
            table.index(["note_number"]).name("idx_purchase_debit_notes_note_number");
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_notes", |table| {
            table.index(["supplier_id"]).name("idx_purchase_debit_notes_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_notes", |table| {
            table.index(["purchase_id"]).name("idx_purchase_debit_notes_purchase_id");
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_notes", |table| {
            table.index(["created_at"]).name("idx_purchase_debit_notes_created_at");
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_notes", |table| {
            table.index(["created_by"]).name("fk_purchase_debit_notes_created_by");
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_notes", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("purchase_debit_note_number_sequence", |table| {
            table.index(["company_id"]).name("fk_purchase_debit_note_number_sequence_company");
        })
        .await?;
    Ok(())
}
