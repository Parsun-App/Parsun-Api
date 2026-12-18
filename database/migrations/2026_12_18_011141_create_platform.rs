use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query("CREATE EXTENSION IF NOT EXISTS pg_trgm").statement().await?;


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
            table.check(
            "chk_companies_installation_id",
            col("id").eq("92000000-0000-0000-0000-000000000001"),
            );
            table.check("chk_companies_singleton", col("singleton_key").eq(1));
        })
        .await?;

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

    tx.schema()
        .create("auth_roles", |table| {
            table.uuid("id");
            table.string("name").length(100);
            table.string("description").length(500).nullable();
            table.boolean("active").default(true);
            table.big_integer("version").default(0);
            table.string("system_key").length(40).nullable();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["name"]).name("auth_roles_name");
            table.unique(["system_key"]).name("auth_roles_system_key");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_roles_company");
            table.index(["company_id"]).name("fk_auth_roles_company");
        })
        .await?;

    tx.schema()
        .create("auth_role_permissions", |table| {
            table.uuid("role_id");
            table.string("module").length(40);
            table.string("action").length(50);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["role_id", "module", "action"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_role_permissions_company");
            table.foreign(["role_id"]).references("auth_roles", ["id"]).name("fk_role_permission_role").cascade_on_delete();
            table.index(["company_id"]).name("fk_auth_role_permissions_company");
        })
        .await?;

    tx.schema()
        .create("auth_departments", |table| {
            table.uuid("id");
            table.string("name").length(100);
            table.string("description").length(500).nullable();
            table.boolean("active").default(true);
            table.big_integer("version").default(0);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["name"]).name("auth_departments_name");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_departments_company");
            table.index(["company_id"]).name("fk_auth_departments_company");
        })
        .await?;

    tx.schema()
        .create("auth_administration_lock", |table| {
            table.integer("id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_administration_lock_company");
            table.index(["company_id"]).name("fk_auth_administration_lock_company");
        })
        .await?;

    tx.schema()
        .create("users", |table| {
            table.uuid("id");
            table.string("email").length(255);
            table.string("user_name").length(100);
            table.string("password_hash").length(255);
            table.string("role").length(20).default("OPERATOR");
            table.boolean("active").default(true);
            table.boolean("email_verified").default(false);
            table.decimal("commission_deduction_percentage", 5, 2).default("1.00");
            table.timestamp("created_at");
            table.timestamp("updated_at");
            table.string("first_name").length(100);
            table.string("last_name").length(100);
            table.jsonb("address").nullable();
            table.uuid("role_id");
            table.uuid("department_id");
            table.string("phone").length(16).nullable();
            table.string("photo_path").length(500).nullable();
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["email"]).name("users_email");
            table.primary(["id"]);
            table.foreign(["role_id"]).references("auth_roles", ["id"]).name("fk_users_access_role");
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_users_company");
            table.foreign(["department_id"]).references("auth_departments", ["id"]).name("fk_users_department");
            table.index(["email"]).name("idx_users_email");
            table.index(["active"]).name("idx_users_active");
            table.index(["role"]).name("idx_users_role");
            table.index(["role_id"]).name("fk_users_access_role");
            table.index(["department_id"]).name("fk_users_department");
            table.index(["company_id"]).name("fk_users_company");
        })
        .await?;

    tx.schema()
        .create("email_verification_tokens", |table| {
            table.uuid("id");
            table.uuid("user_id");
            table.char("token_hash").length(64);
            table.timestamp("expires_at").precision(6);
            table.timestamp("used_at").precision(6).nullable();
            table.timestamp("created_at").precision(6);
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.unique(["token_hash"]).name("email_verification_tokens_token_hash");
            table.primary(["id"]);
            table.foreign(["user_id"]).references("users", ["id"]).name("fk_email_verification_user").cascade_on_delete();
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_email_verification_company");
            table.index(["user_id"]).name("idx_email_verification_user");
            table.index(["company_id"]).name("fk_email_verification_company");
        })
        .await?;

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
            table.index(["subject_id"]).name("idx_refresh_tokens_subject_id");
            table.index(["subject_type"]).name("idx_refresh_tokens_subject_type");
            table.index(["token"]).name("idx_refresh_tokens_token");
            table.index(["expires_at"]).name("idx_refresh_tokens_expires_at");
            table.index(["revoked"]).name("idx_refresh_tokens_revoked");
            table.index(["company_id"]).name("fk_refresh_tokens_company");
        })
        .await?;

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
            table.index(["user_id"]).name("idx_notifications_user_id");
            table.index(["user_id", "is_read"]).name("idx_notifications_user_read");
            table.index(["customer_id"]).name("idx_notifications_customer_id");
            table.index(["customer_id", "is_read"]).name("idx_notifications_customer_read");
            table.index(["created_at"]).name("idx_notifications_created_at");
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
            table.index(["company_id"]).name("fk_notification_module_preferences_company");
        })
        .await?;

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
            table.index(["company_id"]).name("fk_auth_mfa_company");
        })
        .await?;

    tx.schema()
        .create("auth_user_preferences", |table| {
            table.uuid("user_id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.string("theme_mode").length(10).default("system");
            table.string("color_mode").length(15).default("minimal");
            table.boolean("shortcuts_enabled").default(false);
            table.boolean("show_shortcut_hints").default(true);
            table.string("language").length(2).default("es");
            table.primary(["user_id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_user_preferences_company");
            table.foreign(["user_id"]).references("users", ["id"]).name("fk_auth_user_preferences_user").cascade_on_delete();
            table.check(
            "chk_auth_user_preferences_colors",
            col("color_mode").is_in(["minimal", "informative"]),
            );
            table.check("chk_auth_user_preferences_language", col("language").is_in(["es", "en"]));
            table.check(
            "chk_auth_user_preferences_theme",
            col("theme_mode").is_in(["system", "light", "dark"]),
            );
            table.index(["company_id"]).name("fk_auth_user_preferences_company");
        })
        .await?;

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
            table.index(["entity_type", "entity_id", "occurred_at"]).name("idx_audit_entity");
            table.index(["actor_id", "occurred_at"]).name("idx_audit_actor");
            table.index(["module", "action", "occurred_at"]).name("idx_audit_action");
            table.index(["company_id", "occurred_at"]).name("idx_audit_company_date");
            table.index(["company_id"]).name("fk_audit_events_company");
            table.index(["actor_id"]).name("fk_audit_events_actor");
        })
        .await?;

    tx.query("CREATE INDEX IF NOT EXISTS idx_users_user_name_trgm ON users USING gin (user_name gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_users_email_trgm ON users USING gin (email gin_trgm_ops)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_notifications_user_created ON notifications (user_id, created_at DESC)").statement().await?;
    tx.query("CREATE INDEX IF NOT EXISTS idx_notifications_customer_created ON notifications (customer_id, created_at DESC)").statement().await?;
    Ok(())
}
