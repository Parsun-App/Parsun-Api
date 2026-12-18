use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {


    tx.schema()
        .create("customers", |table| {
            table.uuid("id");
            table.big_integer("code");
            table.string("legal_name").length(200);
            table.string("type").length(50);
            table.string("rif").length(50);
            table.string("alias").length(100);
            table.integer("credit_days").default(0);
            table.decimal("credit_limit", 15, 2).default("0.00");
            table.text("notes");
            table.uuid("price_type_id").nullable();
            table.boolean("active").default(true);
            table.boolean("portal_access").default(false);
            table.string("portal_password").length(255).nullable();
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["code"]).name("customers_code");
            table.unique(["rif"]).name("customers_rif");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_customers_company");
            table.foreign(["price_type_id"]).references("price_types", ["id"]).name("fk_customers_price_type").null_on_delete();
            table.index(["code"]).name("idx_customers_code");
            table.index(["active"]).name("idx_customers_active");
            table.index(["type"]).name("idx_customers_type");
            table.index(["portal_access"]).name("idx_customers_portal_access");
            table.index(["price_type_id"]).name("idx_customers_price_type");
            table.index(["company_id"]).name("fk_customers_company");
        })
        .await?;

    tx.schema()
        .create("customer_emails", |table| {
            table.uuid("id");
            table.uuid("customer_id");
            table.string("email").length(255);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_customer_emails_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_customer_emails_customer").cascade_on_delete();
            table.index(["customer_id"]).name("idx_customer_emails_customer_id");
            table.index(["company_id"]).name("fk_customer_emails_company");
        })
        .await?;

    tx.schema()
        .create("customer_phones", |table| {
            table.uuid("id");
            table.uuid("customer_id");
            table.string("phone").length(50);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_customer_phones_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_customer_phones_customer").cascade_on_delete();
            table.index(["customer_id"]).name("idx_customer_phones_customer_id");
            table.index(["company_id"]).name("fk_customer_phones_company");
        })
        .await?;

    tx.schema()
        .create("customer_addresses", |table| {
            table.uuid("id");
            table.uuid("customer_id");
            table.text("address");
            table.boolean("billing").default(false);
            table.boolean("active").default(true);
            table.timestamp("created_at").precision(6).use_current().precision(6);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_customer_addresses_company");
            table.foreign(["customer_id"]).references("customers", ["id"]).name("fk_customer_addresses_customer").cascade_on_delete();
            table.index(["customer_id"]).name("idx_customer_addresses_customer_id");
            table.index(["billing"]).name("idx_customer_addresses_billing");
            table.index(["company_id"]).name("fk_customer_addresses_company");
        })
        .await?;

    tx.schema()
        .create("customer_balances", |table| {
            table.uuid("id");
            table.uuid("customer_id");
            table.decimal("total_balance", 15, 2).default("0.00");
            table.timestamp("created_at").nullable().use_current();
            table.timestamp("updated_at").nullable().use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["customer_id"]).name("customer_balances_customer_id");
            table.primary(["id"]);
            table.foreign(["customer_id"]).references("customers", ["id"]).name("customer_balances_ibfk_1");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_customer_balances_company");
            table.index(["company_id"]).name("fk_customer_balances_company");
        })
        .await?;

    tx.schema()
        .create("balance_tx_sequence", |table| {
            table.integer("year");
            table.integer("next_value").default(1);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["year"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_balance_tx_sequence_company");
            table.index(["company_id"]).name("fk_balance_tx_sequence_company");
        })
        .await?;

    tx.schema()
        .create("balance_transactions", |table| {
            table.uuid("id");
            table.uuid("customer_id");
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
            table.foreign(["customer_id"]).references("customers", ["id"]).name("balance_transactions_ibfk_1");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_balance_transactions_company");
            table.index(["customer_id"]).name("idx_bt_customer");
            table.index(["type"]).name("idx_bt_type");
            table.index(["reference_type", "reference_id"]).name("idx_bt_reference");
            table.index(["number"]).name("idx_bt_number");
            table.index(["reference_number"]).name("idx_bt_reference_number");
            table.index(["company_id"]).name("fk_balance_transactions_company");
        })
        .await?;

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
            table.index(["code"]).name("idx_suppliers_code");
            table.index(["rif"]).name("idx_suppliers_rif");
            table.index(["active"]).name("idx_suppliers_active");
            table.index(["type"]).name("idx_suppliers_type");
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
            table.index(["supplier_id"]).name("idx_supplier_emails_supplier_id");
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
            table.index(["supplier_id"]).name("idx_supplier_phones_supplier_id");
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
            table.index(["supplier_id"]).name("idx_supplier_addresses_supplier_id");
            table.index(["billing"]).name("idx_supplier_addresses_billing");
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
            table.index(["supplier_id"]).name("idx_sbt_supplier");
            table.index(["type"]).name("idx_sbt_type");
            table.index(["reference_type", "reference_id"]).name("idx_sbt_reference");
            table.index(["number"]).name("idx_sbt_number");
            table.index(["company_id"]).name("fk_supplier_balance_transactions_company");
        })
        .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_customers_legal_name_trgm ON customers USING gin (legal_name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_customers_rif_trgm ON customers USING gin (rif gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_suppliers_legal_name_trgm ON suppliers USING gin (legal_name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_suppliers_rif_trgm ON suppliers USING gin (rif gin_trgm_ops)").statement().await?;
    Ok(())
}
