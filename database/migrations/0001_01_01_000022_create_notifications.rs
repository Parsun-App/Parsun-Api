use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("notifications", |table| {
            table.uuid("id");
            table.uuid("user_id").nullable();
            table.string("type").length(50);
            table.string("title").length(200);
            table.string("message").length(1000);
            table.string("reference_type").length(50).nullable();
            table.uuid("reference_id").nullable();
            table.uuid("customer_id").nullable();
            table.boolean("is_read").default(false);
            table.timestamp("read_at").nullable();
            table.timestamp("created_at").use_current();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.string("title_key").length(150).nullable();
            table.string("message_key").length(150).nullable();
            table.jsonb("message_arguments").nullable();
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_notifications_company");
            table.foreign(["user_id"]).references("users", ["id"]).name("fk_notifications_user");
        })
        .await?;
    tx.schema()
        .alter("notifications", |table| {
            table.index(["user_id"]).name("idx_notifications_user_id");
        })
        .await?;
    tx.schema()
        .alter("notifications", |table| {
            table.index(["user_id", "is_read"]).name("idx_notifications_user_read");
        })
        .await?;
    tx.schema()
        .alter("notifications", |table| {
            table.index(["customer_id"]).name("idx_notifications_customer_id");
        })
        .await?;
    tx.schema()
        .alter("notifications", |table| {
            table.index(["customer_id", "is_read"]).name("idx_notifications_customer_read");
        })
        .await?;
    tx.schema()
        .alter("notifications", |table| {
            table.index(["created_at"]).name("idx_notifications_created_at");
        })
        .await?;
    tx.schema()
        .alter("notifications", |table| {
            table.index(["company_id"]).name("fk_notifications_company");
        })
        .await?;
    tx.schema()
        .create("notification_preferences", |table| {
            table.uuid("user_id");
            table.boolean("enabled").default(true);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.timestamp("updated_at").use_current();
            table.primary(["user_id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_notification_preferences_company");
            table.foreign(["user_id"]).references("users", ["id"]).name("fk_notification_preferences_user").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("notification_preferences", |table| {
            table.index(["company_id"]).name("fk_notification_preferences_company");
        })
        .await?;
    tx.schema()
        .create("notification_module_preferences", |table| {
            table.uuid("user_id");
            table.string("module").length(50);
            table.boolean("enabled").default(true);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.timestamp("updated_at").use_current();
            table.primary(["user_id", "module"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_notification_module_preferences_company");
            table.foreign(["user_id"]).references("users", ["id"]).name("fk_notification_module_preferences_user").cascade_on_delete();
        })
        .await?;
    tx.schema()
        .alter("notification_module_preferences", |table| {
            table.index(["company_id"]).name("fk_notification_module_preferences_company");
        })
        .await?;
    Ok(())
}
