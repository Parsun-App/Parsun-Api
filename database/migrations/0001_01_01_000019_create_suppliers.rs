use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("suppliers", |table| {
            table.uuid("id");
            table.big_integer("code");
            table.string("legal_name").length(200);
            table.string("alias").length(100);
            table.string("type").length(50);
            table.string("rif").length(50);
            table.integer("credit_days").default(0);
            table.decimal("credit_limit", 15, 2).default("0.00");
            table.text("notes").nullable();
            table.boolean("active").default(true);
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.unique(["code"]).name("suppliers_code");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_suppliers_company");
        })
        .await?;
    tx.schema()
        .alter("suppliers", |table| {
            table.index(["code"]).name("idx_suppliers_code");
        })
        .await?;
    tx.schema()
        .alter("suppliers", |table| {
            table.index(["rif"]).name("idx_suppliers_rif");
        })
        .await?;
    tx.schema()
        .alter("suppliers", |table| {
            table.index(["active"]).name("idx_suppliers_active");
        })
        .await?;
    tx.schema()
        .alter("suppliers", |table| {
            table.index(["type"]).name("idx_suppliers_type");
        })
        .await?;
    tx.schema()
        .alter("suppliers", |table| {
            table.index(["company_id"]).name("fk_suppliers_company");
        })
        .await?;
    tx.schema()
        .create("supplier_emails", |table| {
            table.uuid("id");
            table.uuid("supplier_id");
            table.string("email").length(255);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_emails_company");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_supplier_emails_supplier").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("supplier_emails", |table| {
            table.index(["supplier_id"]).name("idx_supplier_emails_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("supplier_emails", |table| {
            table.index(["company_id"]).name("fk_supplier_emails_company");
        })
        .await?;
    tx.schema()
        .create("supplier_phones", |table| {
            table.uuid("id");
            table.uuid("supplier_id");
            table.string("phone").length(50);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_phones_company");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_supplier_phones_supplier").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("supplier_phones", |table| {
            table.index(["supplier_id"]).name("idx_supplier_phones_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("supplier_phones", |table| {
            table.index(["company_id"]).name("fk_supplier_phones_company");
        })
        .await?;
    tx.schema()
        .create("supplier_addresses", |table| {
            table.uuid("id");
            table.uuid("supplier_id");
            table.text("address");
            table.boolean("billing").default(false);
            table.boolean("active").default(true);
            table.timestamp("created_at").precision(6).use_current().precision(6);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_addresses_company");
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_supplier_addresses_supplier").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("supplier_addresses", |table| {
            table.index(["supplier_id"]).name("idx_supplier_addresses_supplier_id");
        })
        .await?;
    tx.schema()
        .alter("supplier_addresses", |table| {
            table.index(["billing"]).name("idx_supplier_addresses_billing");
        })
        .await?;
    tx.schema()
        .alter("supplier_addresses", |table| {
            table.index(["company_id"]).name("fk_supplier_addresses_company");
        })
        .await?;
    tx.schema()
        .create("supplier_balances", |table| {
            table.uuid("id");
            table.uuid("supplier_id");
            table.decimal("total_balance", 15, 2).default("0.00");
            table.timestamp("created_at").nullable().use_current();
            table.timestamp("updated_at").nullable().use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["supplier_id"]).name("supplier_balances_supplier_id");
            table.primary(["id"]);
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_supplier_balances_supplier");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_balances_company");
        })
        .await?;
    tx.schema()
        .alter("supplier_balances", |table| {
            table.index(["company_id"]).name("fk_supplier_balances_company");
        })
        .await?;
    tx.schema()
        .create("supplier_balance_tx_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_balance_tx_sequence_company");
        })
        .await?;
    tx.schema()
        .alter("supplier_balance_tx_sequence", |table| {
            table.index(["company_id"]).name("fk_supplier_balance_tx_sequence_company");
        })
        .await?;
    tx.schema()
        .create("supplier_balance_transactions", |table| {
            table.uuid("id");
            table.uuid("supplier_id");
            table.string("type").length(20);
            table.decimal("amount", 15, 2);
            table.string("reference_type").length(20);
            table.uuid("reference_id").nullable();
            table.string("number").length(100).nullable();
            table.string("reference_number").length(100).nullable();
            table.uuid("created_by").nullable();
            table.timestamp("created_at").nullable().use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["supplier_id"]).references("suppliers", ["id"]).name("fk_supplier_balance_transactions_supplier");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_supplier_balance_transactions_company");
        })
        .await?;
    tx.schema()
        .alter("supplier_balance_transactions", |table| {
            table.index(["supplier_id"]).name("idx_sbt_supplier");
        })
        .await?;
    tx.schema()
        .alter("supplier_balance_transactions", |table| {
            table.index(["type"]).name("idx_sbt_type");
        })
        .await?;
    tx.schema()
        .alter("supplier_balance_transactions", |table| {
            table.index(["reference_type", "reference_id"]).name("idx_sbt_reference");
        })
        .await?;
    tx.schema()
        .alter("supplier_balance_transactions", |table| {
            table.index(["number"]).name("idx_sbt_number");
        })
        .await?;
    tx.schema()
        .alter("supplier_balance_transactions", |table| {
            table.index(["company_id"]).name("fk_supplier_balance_transactions_company");
        })
        .await?;
    Ok(())
}
