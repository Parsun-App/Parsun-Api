use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("auth_mfa", |table| {
            table.string("subject_id").length(36);
            table.boolean("enabled").default(false);
            table.string("secret").length(255).nullable();
            table.timestamp("setup_expires_at").precision(6).nullable();
            table.big_integer("last_step").default(-1);
            table.text("recovery_hashes");
            table.string("challenge_hash").length(64).nullable();
            table.timestamp("challenge_expires_at").precision(6).nullable();
            table.integer("failures").default(0);
            table.timestamp("locked_until").precision(6).nullable();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["challenge_hash"]).name("auth_mfa_challenge_hash");
            table.primary(["subject_id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_mfa_company");
        })
        .await?;
    tx.schema()
        .alter("auth_mfa", |table| {
            table.index(["company_id"]).name("fk_auth_mfa_company");
        })
        .await?;
    Ok(())
}
