use laravel::db;
use uuid::Uuid;

use super::{
    TS, admin_id, customer_estrella, customer_sol, dec, id, price_type_detal, price_type_mayor,
    supplier_caribe, supplier_central, ts, warehouse_main, warehouse_secondary,
};

const PORTAL_PASSWORD_HASH: &str = "$2a$10$WTOBvAu4GKi0O13UQiL3n.62XjcFaQvBiC0awMpv8t.biw7zBR1J.";

async fn insert_contact(
    table: &str,
    id_column: &str,
    value_column: &str,
    prefix: &str,
    parent_id: Uuid,
    value: &str,
) -> laravel::Result<()> {
    let row_id = id(&format!("base.{prefix}"));
    let sql = format!(
        "INSERT INTO {table} (id, {id_column}, {value_column}) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING"
    );
    db::default_connection()?
        .query(laravel::db::AssertSqlSafe(sql))
        .bind(row_id)
        .bind(parent_id)
        .bind(value.to_owned())
        .insert()
        .await?;
    Ok(())
}

pub async fn seed() -> laravel::Result<()> {
    for (customer_id, code, legal_name, rif, alias, credit_days, credit_limit, price_type_id, portal_access, portal_password) in [
        (
            customer_estrella(),
            1001i64,
            "Distribuidora La Estrella, C.A.",
            "J-30123456-7",
            "La Estrella",
            30,
            "5000.00",
            price_type_detal(),
            true,
            Some(PORTAL_PASSWORD_HASH.to_owned()),
        ),
        (
            customer_sol(),
            1002i64,
            "Comercializadora El Sol, C.A.",
            "J-30987654-3",
            "El Sol",
            15,
            "2500.00",
            price_type_mayor(),
            false,
            None,
        ),
    ] {
        let kind = "BUSINESS";
        let credit_limit = dec(credit_limit);
        let notes = "Cliente de datos base";
        let created_at = ts(TS);
        let updated_at = ts(TS);
        db::query!(
            "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, credit_limit, notes,
                                    price_type_id, active, portal_access, portal_password, created_at, updated_at)
             VALUES ({customer_id}, {code}, {legal_name}, {kind}, {rif}, {alias}, {credit_days}, {credit_limit},
                     {notes}, {price_type_id}, true, {portal_access}, {portal_password}, {created_at}, {updated_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    for (key, customer_id, email) in [
        ("customer-email.estrella", customer_estrella(), "compras@laestrella.local"),
        ("customer-email.sol", customer_sol(), "compras@elsol.local"),
    ] {
        insert_contact(
            "customer_emails",
            "customer_id",
            "email",
            key,
            customer_id,
            email,
        )
        .await?;
    }
    for (key, customer_id, phone) in [
        ("customer-phone.estrella", customer_estrella(), "+58-212-5550101"),
        ("customer-phone.sol", customer_sol(), "+58-241-5550102"),
    ] {
        insert_contact(
            "customer_phones",
            "customer_id",
            "phone",
            key,
            customer_id,
            phone,
        )
        .await?;
    }
    for (key, customer_id, address) in [
        (
            "customer-address.estrella",
            customer_estrella(),
            "Av. Principal, Torre Parsun, Caracas",
        ),
        (
            "customer-address.sol",
            customer_sol(),
            "Av. Bolivar, Centro Comercial El Sol, Valencia",
        ),
    ] {
        let address_id = id(&format!("base.{key}"));
        let billing = true;
        let active = true;
        let created_at = ts(TS);
        db::query!(
            "INSERT INTO customer_addresses (id, customer_id, address, billing, active, created_at)
             VALUES ({address_id}, {customer_id}, {address}, {billing}, {active}, {created_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    for (key, customer_id, warehouse_id) in [
        ("customer-access.estrella.main", customer_estrella(), warehouse_main()),
        ("customer-access.sol.main", customer_sol(), warehouse_main()),
        ("customer-access.sol.secondary", customer_sol(), warehouse_secondary()),
    ] {
        let access_id = id(&format!("base.{key}"));
        let granted_at = ts(TS);
        let granted_by = admin_id();
        db::query!(
            "INSERT INTO customer_warehouse_access (id, customer_id, warehouse_id, granted_at, granted_by)
             VALUES ({access_id}, {customer_id}, {warehouse_id}, {granted_at}, {granted_by})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    for (supplier_id, code, legal_name, alias, rif, credit_days, credit_limit) in [
        (
            supplier_central(),
            2001i64,
            "Distribuidora Central, C.A.",
            "Central",
            "J-40123456-8",
            30,
            "10000.00",
        ),
        (
            supplier_caribe(),
            2002i64,
            "Importadora del Caribe, C.A.",
            "Caribe",
            "J-40987654-2",
            15,
            "5000.00",
        ),
    ] {
        let kind = "JURIDICO";
        let credit_limit = dec(credit_limit);
        let notes = "Proveedor de datos base";
        let created_at = ts(TS);
        let updated_at = ts(TS);
        db::query!(
            "INSERT INTO suppliers (id, code, legal_name, alias, type, rif, credit_days, credit_limit, notes,
                                    active, created_at, updated_at)
             VALUES ({supplier_id}, {code}, {legal_name}, {alias}, {kind}, {rif}, {credit_days}, {credit_limit},
                     {notes}, true, {created_at}, {updated_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    for (key, supplier_id, email) in [
        ("supplier-email.central", supplier_central(), "ventas@central.local"),
        ("supplier-email.caribe", supplier_caribe(), "ventas@caribe.local"),
    ] {
        insert_contact(
            "supplier_emails",
            "supplier_id",
            "email",
            key,
            supplier_id,
            email,
        )
        .await?;
    }
    for (key, supplier_id, phone) in [
        ("supplier-phone.central", supplier_central(), "+58-212-5550201"),
        ("supplier-phone.caribe", supplier_caribe(), "+58-241-5550202"),
    ] {
        insert_contact(
            "supplier_phones",
            "supplier_id",
            "phone",
            key,
            supplier_id,
            phone,
        )
        .await?;
    }
    for (key, supplier_id, address) in [
        (
            "supplier-address.central",
            supplier_central(),
            "Zona Industrial, Galpon 10, Caracas",
        ),
        (
            "supplier-address.caribe",
            supplier_caribe(),
            "Puerto de Valencia, Galpon 5, Valencia",
        ),
    ] {
        let address_id = id(&format!("base.{key}"));
        let billing = true;
        let active = true;
        let created_at = ts(TS);
        db::query!(
            "INSERT INTO supplier_addresses (id, supplier_id, address, billing, active, created_at)
             VALUES ({address_id}, {supplier_id}, {address}, {billing}, {active}, {created_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}
