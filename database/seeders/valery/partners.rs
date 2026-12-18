use laravel::db;
use laravel::db::seeder;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use uuid::Uuid;

use super::csv::{
    admin_user_id, date_or, int_value, is_valid_email, is_valid_rif, load, money, or_default, seed_id, text, timestamp,
    trim,
};

const TS_CUSTOMERS: &str = "2026-01-01T09:00:00Z";
const TS_SUPPLIERS: &str = "2026-01-01T10:00:00Z";
const TS_ACCESS: &str = "2026-01-01T12:00:00Z";

const ADDRESSES: [&str; 12] = [
    "Calle Principal, Punta de Piedras",
    "Av. Bolivar, Sector El Muelle, Punta de Piedras",
    "Calle La Marina, Boca del Rio",
    "Sector Playa El Tirano, Calle Los Pescadores",
    "Av. Juan Bautista Arismendi, Punta de Piedras",
    "Calle Maneiro, Sector Los Bagres, Punta de Piedras",
    "Sector Las Maritas, Calle El Colegio",
    "Calle Guevara, Sector Centro, Punta de Piedras",
    "Sector El Cocal, Boca del Rio",
    "Calle Las Flores, Punta de Piedras",
    "Sector El Rincon, Calle Real, Punta de Piedras",
    "Av. Francisco Fajardo, Sector La Guardia",
];

#[derive(Clone)]
struct CustomerRow {
    id: Uuid,
    code: i64,
    legal_name: String,
    kind: String,
    rif: String,
    alias: String,
    credit_days: i32,
    credit_limit: Decimal,
    notes: String,
    price_type_id: Uuid,
    active: bool,
    portal_access: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}
#[derive(Clone)]
struct EmailRow {
    id: Uuid,
    customer_id: Uuid,
    email: String,
}
#[derive(Clone)]
struct PhoneRow {
    id: Uuid,
    customer_id: Uuid,
    phone: String,
}
#[derive(Clone)]
struct AddressRow {
    id: Uuid,
    customer_id: Uuid,
    address: String,
    billing: bool,
    active: bool,
    created_at: Timestamp,
}
#[derive(Clone)]
struct BalanceRow {
    id: Uuid,
    customer_id: Uuid,
    total_balance: Decimal,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct SupplierRow {
    id: Uuid,
    code: i64,
    legal_name: String,
    alias: String,
    kind: String,
    rif: String,
    credit_days: i32,
    credit_limit: Decimal,
    notes: String,
    active: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}
#[derive(Clone)]
struct SupplierEmailRow {
    id: Uuid,
    supplier_id: Uuid,
    email: String,
}
#[derive(Clone)]
struct SupplierPhoneRow {
    id: Uuid,
    supplier_id: Uuid,
    phone: String,
}
#[derive(Clone)]
struct SupplierAddressRow {
    id: Uuid,
    supplier_id: Uuid,
    address: String,
    billing: bool,
    active: bool,
    created_at: Timestamp,
}

#[derive(Clone)]
struct AccessRow {
    id: Uuid,
    customer_id: Uuid,
    warehouse_id: Uuid,
    granted_at: Timestamp,
    granted_by: Uuid,
}

fn valery_address(index: i64) -> String {
    let position = index.rem_euclid(12) as usize;
    format!("{}, Municipio Tubores", ADDRESSES[position])
}

fn resolve_address(raw: &str, index: i64) -> String {
    let value = trim(raw, 500);
    let normalized = value.to_uppercase();
    if value.is_empty()
        || normalized == "SIN DIRECCION"
        || normalized == "N/A"
        || normalized == "01"
        || normalized == "-"
        || normalized == "."
    {
        valery_address(index)
    } else {
        value
    }
}

fn customer_type(rif: &str) -> String {
    let value = rif.trim().to_uppercase();
    if value.starts_with('J') || value.starts_with('G') || value.starts_with('E') || value.starts_with('P') {
        "BUSINESS".into()
    } else {
        "INDIVIDUAL".into()
    }
}

fn supplier_type(rif: &str) -> String {
    let value = rif.trim().to_uppercase();
    if value.starts_with('J') || value.starts_with('G') || value.starts_with('E') || value.starts_with('P') {
        "JURIDICO".into()
    } else {
        "NATURAL".into()
    }
}

fn synthetic_rif(code: &str, used: &mut std::collections::HashSet<String>, business: bool) -> String {
    let mut base: i64 = 0;
    for ch in code.chars() {
        base = (base * 31 + (ch as i64)) % 100_000_000;
    }
    for attempt in 0..1000 {
        let candidate = format!(
            "{}-{:08}-{}",
            if business { "J" } else { "V" },
            (base + attempt) % 100_000_000,
            attempt % 10
        );
        if used.insert(candidate.clone()) {
            return candidate;
        }
    }
    format!("V-{:08}-0", base)
}

fn sequential_code(sequence: i64, used: &mut std::collections::HashSet<i64>) -> i64 {
    let mut candidate = sequence;
    while !used.insert(candidate) {
        candidate += 1;
    }
    candidate
}

#[seeder]
pub async fn valery_customers() -> laravel::Result<()> {
    let created = timestamp(TS_CUSTOMERS);
    let existing_codes: Vec<i64> = db::query!("SELECT code FROM customers").select_as::<i64>().await?;
    let existing_rifs: Vec<String> = db::query!("SELECT rif FROM customers").select_as::<String>().await?;
    let mut used_codes: std::collections::HashSet<i64> = existing_codes.into_iter().collect();
    let mut used_rifs: std::collections::HashSet<String> = existing_rifs.into_iter().collect();

    let rows = load(include_bytes!("customers.csv.gz"));
    let mut customers = Vec::new();
    let mut emails = Vec::new();
    let mut phones = Vec::new();
    let mut addresses = Vec::new();
    let mut balances = Vec::new();
    let mut sequence = 0i64;

    for row in &rows {
        let code = text(row, 0);
        if code.is_empty() {
            continue;
        }
        sequence += 1;
        let id = seed_id(&format!("valery.customer.{code}"));
        let raw_rif = trim(text(row, 2), 50).to_uppercase();
        let mut rif = if is_valid_rif(&raw_rif) {
            raw_rif.clone()
        } else {
            String::new()
        };
        if rif.is_empty() || !used_rifs.insert(rif.clone()) {
            let business = raw_rif.starts_with('J')
                || raw_rif.starts_with('G')
                || raw_rif.starts_with('E')
                || raw_rif.starts_with('P');
            rif = synthetic_rif(code, &mut used_rifs, business);
        }
        let mut legal_name = trim(text(row, 1), 200);
        if legal_name.chars().count() < 2 {
            legal_name = format!("CLIENTE {code}");
        }
        let kind = customer_type(text(row, 2));
        customers.push(CustomerRow {
            id,
            code: sequential_code(sequence, &mut used_codes),
            legal_name: legal_name.clone(),
            kind,
            rif,
            alias: trim(&legal_name, 100),
            credit_days: int_value(text(row, 13)),
            credit_limit: money(row, 12),
            notes: "Importado de Valery".into(),
            price_type_id: seed_id("valery.price-type.minimo"),
            active: !text(row, 14).eq_ignore_ascii_case("I"),
            portal_access: false,
            created_at: created.clone(),
            updated_at: created.clone(),
        });

        for (suffix, index) in [(".1", 5usize), (".2", 6usize)] {
            let email = trim(text(row, index), 255).to_lowercase();
            if !email.is_empty() && is_valid_email(&email) {
                emails.push(EmailRow {
                    id: seed_id(&format!("valery.customer-email.{code}{suffix}.0")),
                    customer_id: id,
                    email,
                });
            }
        }
        for (counter, part) in text(row, 3)
            .split(|c| c == ',' || c == ';' || c == '/' || c == '|')
            .enumerate()
        {
            if counter >= 3 {
                break;
            }
            let phone = trim(part, 50);
            if !phone.is_empty() {
                phones.push(PhoneRow {
                    id: seed_id(&format!("valery.customer-phone.{code}.p{}.0", counter + 1)),
                    customer_id: id,
                    phone,
                });
            }
        }
        let mobile = trim(text(row, 4), 50);
        if !mobile.is_empty() {
            phones.push(PhoneRow {
                id: seed_id(&format!("valery.customer-phone.{code}.m.0")),
                customer_id: id,
                phone: mobile,
            });
        }
        addresses.push(AddressRow {
            id: seed_id(&format!("valery.customer-address.{code}.0")),
            customer_id: id,
            address: resolve_address(text(row, 7), sequence),
            billing: true,
            active: true,
            created_at: created.clone(),
        });
        balances.push(BalanceRow {
            id: seed_id(&format!("valery.customer-balance.{code}")),
            customer_id: id,
            total_balance: "0".parse::<Decimal>().unwrap(),
            created_at: created.clone(),
            updated_at: created.clone(),
        });
    }

    for chunk in customers.chunks(500) {
        db::query!(
            "INSERT INTO customers (id, code, legal_name, type, rif, alias, credit_days, credit_limit, notes, price_type_id, active, portal_access, created_at, updated_at)
             VALUES {...chunk(id, code, legal_name, kind, rif, alias, credit_days, credit_limit, notes, price_type_id, active, portal_access, created_at, updated_at)}
             ON CONFLICT DO NOTHING"
        ).insert().await?;
    }
    for chunk in emails.chunks(500) {
        db::query!(
            "INSERT INTO customer_emails (id, customer_id, email)
             VALUES {...chunk(id, customer_id, email)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    for chunk in phones.chunks(500) {
        db::query!(
            "INSERT INTO customer_phones (id, customer_id, phone)
             VALUES {...chunk(id, customer_id, phone)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    for chunk in addresses.chunks(500) {
        db::query!(
            "INSERT INTO customer_addresses (id, customer_id, address, billing, active, created_at)
             VALUES {...chunk(id, customer_id, address, billing, active, created_at)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    for chunk in balances.chunks(500) {
        db::query!(
            "INSERT INTO customer_balances (id, customer_id, total_balance, created_at, updated_at)
             VALUES {...chunk(id, customer_id, total_balance, created_at, updated_at)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[seeder]
pub async fn valery_suppliers() -> laravel::Result<()> {
    let created = timestamp(TS_SUPPLIERS);
    let existing_codes: Vec<i64> = db::query!("SELECT code FROM suppliers").select_as::<i64>().await?;
    let mut used_codes: std::collections::HashSet<i64> = existing_codes.into_iter().collect();
    let rows = load(include_bytes!("suppliers.csv.gz"));
    let mut suppliers = Vec::new();
    let mut emails = Vec::new();
    let mut phones = Vec::new();
    let mut addresses = Vec::new();
    let mut sequence = 0i64;

    for row in &rows {
        let code = text(row, 0);
        if code.is_empty() {
            continue;
        }
        sequence += 1;
        let id = seed_id(&format!("valery.supplier.{code}"));
        let name = trim(&or_default(text(row, 1), &format!("PROVEEDOR {code}")), 200);
        let raw_rif = trim(text(row, 2), 50).to_uppercase();
        let rif = if is_valid_rif(&raw_rif) {
            raw_rif
        } else {
            let mut used = std::collections::HashSet::new();
            let business = text(row, 2).trim().to_uppercase().starts_with('J');
            synthetic_rif(code, &mut used, business)
        };
        suppliers.push(SupplierRow {
            id,
            code: sequential_code(sequence, &mut used_codes),
            legal_name: name.clone(),
            alias: trim(&name, 100),
            kind: supplier_type(text(row, 2)),
            rif,
            credit_days: int_value(text(row, 9)),
            credit_limit: money(row, 8),
            notes: "Importado de Valery".into(),
            active: !text(row, 10).eq_ignore_ascii_case("I"),
            created_at: created.clone(),
            updated_at: created.clone(),
        });
        let email = trim(text(row, 4), 255).to_lowercase();
        if !email.is_empty() && is_valid_email(&email) {
            emails.push(SupplierEmailRow {
                id: seed_id(&format!("valery.supplier-email.{code}")),
                supplier_id: id,
                email,
            });
        }
        let phone = trim(text(row, 3), 50);
        if !phone.is_empty() {
            phones.push(SupplierPhoneRow {
                id: seed_id(&format!("valery.supplier-phone.{code}.p")),
                supplier_id: id,
                phone,
            });
        }
        addresses.push(SupplierAddressRow {
            id: seed_id(&format!("valery.supplier-address.{code}.0")),
            supplier_id: id,
            address: or_default(text(row, 5), "Sin direccion"),
            billing: true,
            active: true,
            created_at: created.clone(),
        });
    }

    for chunk in suppliers.chunks(500) {
        db::query!(
            "INSERT INTO suppliers (id, code, legal_name, alias, type, rif, credit_days, credit_limit, notes, active, created_at, updated_at)
             VALUES {...chunk(id, code, legal_name, alias, kind, rif, credit_days, credit_limit, notes, active, created_at, updated_at)}
             ON CONFLICT DO NOTHING"
        ).insert().await?;
    }
    for chunk in emails.chunks(500) {
        db::query!(
            "INSERT INTO supplier_emails (id, supplier_id, email)
             VALUES {...chunk(id, supplier_id, email)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    for chunk in phones.chunks(500) {
        db::query!(
            "INSERT INTO supplier_phones (id, supplier_id, phone)
             VALUES {...chunk(id, supplier_id, phone)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    for chunk in addresses.chunks(500) {
        db::query!(
            "INSERT INTO supplier_addresses (id, supplier_id, address, billing, active, created_at)
             VALUES {...chunk(id, supplier_id, address, billing, active, created_at)} ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[seeder]
pub async fn valery_customer_access() -> laravel::Result<()> {
    let granted = timestamp(TS_ACCESS);
    let admin = admin_user_id();
    let customer_codes: Vec<String> = load(include_bytes!("customers.csv.gz"))
        .iter()
        .map(|row| text(row, 0).to_owned())
        .filter(|code| !code.is_empty())
        .collect();
    let warehouse_codes: Vec<String> = load(include_bytes!("warehouses.csv.gz"))
        .iter()
        .map(|row| trim(text(row, 0), 50))
        .filter(|code| !code.is_empty())
        .collect();
    let mut rows = Vec::new();
    for customer_code in &customer_codes {
        let customer_id = seed_id(&format!("valery.customer.{customer_code}"));
        for warehouse_code in &warehouse_codes {
            rows.push(AccessRow {
                id: seed_id(&format!("valery.customer-warehouse.{customer_code}.{warehouse_code}")),
                customer_id,
                warehouse_id: seed_id(&format!("valery.warehouse.{warehouse_code}")),
                granted_at: granted.clone(),
                granted_by: admin,
            });
        }
    }
    for chunk in rows.chunks(500) {
        db::query!(
            "INSERT INTO customer_warehouse_access (id, customer_id, warehouse_id, granted_at, granted_by)
             VALUES {...chunk(id, customer_id, warehouse_id, granted_at, granted_by)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[allow(dead_code)]
fn _keep(_: fn(&str) -> i32) {
    let _ = date_or;
    let _ = super::csv::decimal;
}
