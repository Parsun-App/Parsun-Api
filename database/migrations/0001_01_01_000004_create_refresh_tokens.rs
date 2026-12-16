use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("refresh_tokens", |table| {
            table.uuid("id");
            table.uuid("subject_id");
            table.string("subject_type").length(20).default("USER");
            table.string("token").length(500);
            table.timestamp("expires_at");
            table.boolean("revoked").default(false);
            table.timestamp("created_at");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["token"]).name("refresh_tokens_token");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_refresh_tokens_company");
        })
        .await?;
    tx.schema()
        .alter("refresh_tokens", |table| {
            table.index(["subject_id"]).name("idx_refresh_tokens_subject_id");
        })
        .await?;
    tx.schema()
        .alter("refresh_tokens", |table| {
            table.index(["subject_type"]).name("idx_refresh_tokens_subject_type");
        })
        .await?;
    tx.schema()
        .alter("refresh_tokens", |table| {
            table.index(["token"]).name("idx_refresh_tokens_token");
        })
        .await?;
    tx.schema()
        .alter("refresh_tokens", |table| {
            table.index(["expires_at"]).name("idx_refresh_tokens_expires_at");
        })
        .await?;
    tx.schema()
        .alter("refresh_tokens", |table| {
            table.index(["revoked"]).name("idx_refresh_tokens_revoked");
        })
        .await?;
    tx.schema()
        .alter("refresh_tokens", |table| {
            table.index(["company_id"]).name("fk_refresh_tokens_company");
        })
        .await?;
    Ok(())
}
