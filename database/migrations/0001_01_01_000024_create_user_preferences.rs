use laravel::db::{Transaction, col};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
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
        })
        .await?;
    tx.schema()
        .alter("auth_user_preferences", |table| {
            table.index(["company_id"]).name("fk_auth_user_preferences_company");
        })
        .await?;
    Ok(())
}
