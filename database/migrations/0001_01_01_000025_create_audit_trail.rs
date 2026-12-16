use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_events", |table| {
            table.uuid("id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.string("module").length(60);
            table.string("entity_type").length(40);
            table.uuid("entity_id");
            table.string("entity_label").length(200);
            table.string("entity_secondary_label").length(200).nullable();
            table.string("action").length(40);
            table.uuid("actor_id").nullable();
            table.string("actor_name").length(200);
            table.timestamp("occurred_at").precision(6);
            table.string("description_key").length(150);
            table.jsonb("description_args").nullable();
            table.jsonb("metadata").nullable();
            table.string("source").length(20).default("WEB");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_audit_events_company");
            table.foreign(["actor_id"]).references("users", ["id"]).name("fk_audit_events_actor").null_on_delete();
        })
        .await?;
    tx.schema()
        .alter("audit_events", |table| {
            table.index(["entity_type", "entity_id", "occurred_at"]).name("idx_audit_entity");
        })
        .await?;
    tx.schema()
        .alter("audit_events", |table| {
            table.index(["actor_id", "occurred_at"]).name("idx_audit_actor");
        })
        .await?;
    tx.schema()
        .alter("audit_events", |table| {
            table.index(["module", "action", "occurred_at"]).name("idx_audit_action");
        })
        .await?;
    tx.schema()
        .alter("audit_events", |table| {
            table.index(["company_id", "occurred_at"]).name("idx_audit_company_date");
        })
        .await?;
    tx.schema()
        .alter("audit_events", |table| {
            table.index(["company_id"]).name("fk_audit_events_company");
        })
        .await?;
    tx.schema()
        .alter("audit_events", |table| {
            table.index(["actor_id"]).name("fk_audit_events_actor");
        })
        .await?;
    Ok(())
}
