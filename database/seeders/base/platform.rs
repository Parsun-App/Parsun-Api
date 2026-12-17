use laravel::db;

use super::{TS, admin_id, company_id, id, invoice_credit, ts};

pub async fn seed() -> laravel::Result<()> {
    let company_id_value = company_id();
    let updated_at = ts(TS);
    let units_enabled = true;
    let sell_by_lot_enabled = true;
    db::query!(
        "INSERT INTO company_settings (company_id, units_enabled, sell_by_lot_enabled, updated_at)
         VALUES ({company_id_value}, {units_enabled}, {sell_by_lot_enabled}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    for (key, preset, unit_code, sort_order) in [
        ("unit", "RETAIL", "UNIT", 1),
        ("kg", "RETAIL", "KG", 2),
    ] {
        let setting_id = id(&format!("base.unit-setting.{key}"));
        let enabled = true;
        db::query!(
            "INSERT INTO company_unit_settings (id, company_id, preset, unit_code, enabled, sort_order)
             VALUES ({setting_id}, {company_id_value}, {preset}, {unit_code}, {enabled}, {sort_order})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    let admin = admin_id();
    let theme_mode = "system";
    let color_mode = "minimal";
    let shortcuts_enabled = true;
    let show_shortcut_hints = true;
    let language = "es";
    db::query!(
        "INSERT INTO auth_user_preferences (user_id, theme_mode, color_mode, shortcuts_enabled,
                                            show_shortcut_hints, language)
         VALUES ({admin}, {theme_mode}, {color_mode}, {shortcuts_enabled}, {show_shortcut_hints}, {language})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    let enabled = true;
    db::query!(
        "INSERT INTO notification_preferences (user_id, enabled, updated_at)
         VALUES ({admin}, {enabled}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    let module = "sales";
    db::query!(
        "INSERT INTO notification_module_preferences (user_id, module, enabled, updated_at)
         VALUES ({admin}, {module}, {enabled}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    let notification_id = id("base.notification.1");
    let notification_type = "INVOICE_CREATED";
    let title = "Factura pendiente de pago";
    let message = "La factura FAC-2026-0002 esta pendiente de pago.";
    let reference_type = "INVOICE";
    let reference_id = invoice_credit();
    let is_read = false;
    let created_at = ts(TS);
    db::query!(
        "INSERT INTO notifications (id, user_id, type, title, message, reference_type, reference_id, is_read,
                                    created_at)
         VALUES ({notification_id}, {admin}, {notification_type}, {title}, {message}, {reference_type},
                 {reference_id}, {is_read}, {created_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    let audit_id = id("base.audit.1");
    let module = "sales";
    let entity_type = "invoice";
    let entity_label = "FAC-2026-0002";
    let action = "CREATE";
    let actor_name = "Gabriel Administrator";
    let occurred_at = ts(TS);
    let description_key = "invoice.created";
    db::query!(
        "INSERT INTO audit_events (id, module, entity_type, entity_id, entity_label, action, actor_id, actor_name,
                                   occurred_at, description_key)
         VALUES ({audit_id}, {module}, {entity_type}, {reference_id}, {entity_label}, {action}, {admin},
                 {actor_name}, {occurred_at}, {description_key})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}
