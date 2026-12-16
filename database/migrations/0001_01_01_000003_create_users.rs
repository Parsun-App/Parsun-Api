use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.index(["email"]).name("idx_users_email");
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.index(["active"]).name("idx_users_active");
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.index(["role"]).name("idx_users_role");
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.index(["role_id"]).name("fk_users_access_role");
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
            table.index(["department_id"]).name("fk_users_department");
        })
        .await?;
    tx.schema()
        .alter("users", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("email_verification_tokens", |table| {
            table.index(["user_id"]).name("idx_email_verification_user");
        })
        .await?;
    tx.schema()
        .alter("email_verification_tokens", |table| {
            table.index(["company_id"]).name("fk_email_verification_company");
        })
        .await?;
    Ok(())
}
