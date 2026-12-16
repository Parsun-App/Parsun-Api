use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("companies", |table| {
            table.uuid("id");
            table.small_integer("singleton_key").default(1);
            table.string("legal_name").length(200);
            table.string("trade_name").length(200).nullable();
            table.string("tax_id").length(50).nullable();
            table.string("email").length(254).nullable();
            table.string("phone").length(40).nullable();
            table.string("website").length(255).nullable();
            table.string("street").length(255).nullable();
            table.string("city").length(100).nullable();
            table.string("region").length(100).nullable();
            table.string("country").length(100).nullable();
            table.string("postal_code").length(30).nullable();
            table.string("logo_path").length(500).nullable();
            table.string("pdf_logo_path").length(500).nullable();
            table.unique(["singleton_key"]).name("companies_singleton_key");
            table.primary(["id"]);
        })
        .await?;
    tx.query("ALTER TABLE companies ADD CONSTRAINT chk_companies_installation_id CHECK ((id = '92000000-0000-0000-0000-000000000001'))").statement().await?;
    tx.query("ALTER TABLE companies ADD CONSTRAINT chk_companies_singleton CHECK ((singleton_key = 1))").statement().await?;
    tx.schema()
        .create("company_unit_settings", |table| {
            table.uuid("id");
            table.uuid("company_id");
            table.string("preset").length(30);
            table.string("unit_code").length(20);
            table.boolean("enabled").default(true);
            table.integer("sort_order").default(0);
            table.unique(["company_id", "unit_code"]).name("company_unit_settings_uk_company_unit");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_company_unit_company");
        })
        .await?;
    tx.schema()
        .alter("company_unit_settings", |table| {
            table.index(["company_id"]).name("idx_company_unit_company");
        })
        .await?;
    tx.schema()
        .create("company_settings", |table| {
            table.uuid("company_id");
            table.boolean("units_enabled").default(true);
            table.boolean("sell_by_lot_enabled").default(true);
            table.timestamp("updated_at").use_current();
            table.primary(["company_id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_company_settings_company");
        })
        .await?;
    Ok(())
}
