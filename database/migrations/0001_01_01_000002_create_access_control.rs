use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
        })
        .await?;
    tx.schema()
        .alter("auth_roles", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("auth_role_permissions", |table| {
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
        })
        .await?;
    tx.schema()
        .alter("auth_departments", |table| {
            table.index(["company_id"]).name("fk_auth_departments_company");
        })
        .await?;
    tx.schema()
        .create("auth_administration_lock", |table| {
            table.integer("id");
            table.uuid("company_id").default("92000000-0000-0000-0000-000000000001");
            table.primary(["id"]);
            table.foreign(["company_id"]).references("companies", ["id"]).name("fk_auth_administration_lock_company");
        })
        .await?;
    tx.schema()
        .alter("auth_administration_lock", |table| {
            table.index(["company_id"]).name("fk_auth_administration_lock_company");
        })
        .await?;
    Ok(())
}
