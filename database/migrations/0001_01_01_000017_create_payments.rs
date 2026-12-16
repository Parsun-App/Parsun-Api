use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("payment_methods", |table| {
            table.uuid("id");
            table.string("code").length(20);
            table.string("name").length(100);
            table.string("description").length(500).nullable();
            table.boolean("is_active").default(true);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["code"]).name("payment_methods_code");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_payment_methods_company");
        })
        .await?;
    tx.schema()
        .alter("payment_methods", |table| {
            table.index(["company_id"]).name("fk_payment_methods_company");
        })
        .await?;
    tx.schema()
        .create("payments", |table| {
            table.uuid("id");
            table.string("payment_number").length(20);
            table.uuid("customer_id");
            table.decimal("amount", 15, 2);
            table.uuid("payment_method_id").nullable();
            table.string("source").length(20).default("PAYMENT_METHOD");
            table.string("reference_number").length(100).nullable();
            table.date("payment_date");
            table.string("notes").length(1000).nullable();
            table.string("status").length(20).default("PENDING");
            table.uuid("target_invoice_id");
            table.string("voucher_path").length(500).nullable();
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
            table.unique(["payment_number"]).name("payments_payment_number");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_payments_company");
            table.foreign(["created_by"]).references("users", ["id"]).name("fk_payments_created_by");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_payments_customer");
            table.foreign(["payment_method_id"]).references("payment_methods", ["id"]).name("fk_payments_payment_method").null_on_delete();
            table.foreign(["target_invoice_id"]).references("invoices", ["id"]).name("fk_payments_target_invoice");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["payment_number"]).name("idx_payments_payment_number");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["customer_id"]).name("idx_payments_customer_id");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["status"]).name("idx_payments_status");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["payment_date"]).name("idx_payments_payment_date");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["created_at"]).name("idx_payments_created_at");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["verified_by"]).name("idx_payments_verified_by");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["target_invoice_id"]).name("idx_payments_target_invoice_id");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["payment_method_id"]).name("fk_payments_payment_method");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["created_by"]).name("fk_payments_created_by");
        })
        .await?;
    tx.schema()
        .alter("payments", |table| {
            table.index(["company_id"]).name("fk_payments_company");
        })
        .await?;
    tx.schema()
        .create("payment_allocations", |table| {
            table.uuid("id");
            table.uuid("payment_id");
            table.uuid("invoice_id");
            table.decimal("allocated_amount", 15, 2);
            table.timestamp("created_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_payment_allocations_company");
            table.foreign(["invoice_id"]).references("invoices", ["id"]).name("fk_payment_allocations_invoice");
            table.foreign(["payment_id"]).references("payments", ["id"]).name("fk_payment_allocations_payment").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("payment_allocations", |table| {
            table.index(["payment_id"]).name("idx_payment_allocations_payment_id");
        })
        .await?;
    tx.schema()
        .alter("payment_allocations", |table| {
            table.index(["invoice_id"]).name("idx_payment_allocations_invoice_id");
        })
        .await?;
    tx.schema()
        .alter("payment_allocations", |table| {
            table.index(["company_id"]).name("fk_payment_allocations_company");
        })
        .await?;
    tx.schema()
        .create("payment_number_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_payment_number_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("payment_number_sequence", |table| {
            table.index(["company_id"]).name("fk_payment_number_sequence_company");
        })
        .await?;
    Ok(())
}
