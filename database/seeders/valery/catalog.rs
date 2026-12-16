use laravel::db;
use laravel::db::seeder;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use uuid::Uuid;

use super::csv::{decimal, expand_scientific, int_value, load, money, or_default, seed_id, text, timestamp, trim};

const TS_2026_01_01_08: &str = "2026-01-01T08:00:00Z";
const TS_2025_12_31_23: &str = "2025-12-31T23:00:00Z";

#[derive(Clone)]
struct PriceTypeRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct CategoryRow {
    id: Uuid,
    name: String,
    description: Option<String>,
    active: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct WarehouseRow {
    id: Uuid,
    code: String,
    name: String,
    address: String,
    state: Option<String>,
    municipality: Option<String>,
    postal_code: Option<String>,
    active: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct ProductRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    category_id: Uuid,
    composite: bool,
    base_unit: String,
    active: bool,
    purchase_price: Option<Decimal>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct ProductPriceRow {
    id: Uuid,
    product_id: Uuid,
    price_type_id: Uuid,
    price: Decimal,
}

#[derive(Clone)]
struct StockRow {
    id: Uuid,
    warehouse_id: Uuid,
    product_id: Uuid,
    quantity: Decimal,
    reserved: Decimal,
    last_movement_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct MovementRow {
    id: Uuid,
    warehouse_id: Uuid,
    product_id: Uuid,
    movement_type: String,
    quantity: Decimal,
    previous_stock: Decimal,
    new_stock: Decimal,
    reference_type: String,
    reference_number: String,
    notes: String,
    created_at: Timestamp,
}

fn base_unit(code: &str) -> String {
    let value = code.trim().to_uppercase();
    if value.starts_with("NYLON") {
        return "M".to_owned();
    }
    if value.starts_with("MONET") {
        return "KG".to_owned();
    }
    if value.starts_with("ANCLA")
        || value.starts_with("ESTOPA")
        || value == "EST-001"
        || value == "CLAVO008"
    {
        return "KG".to_owned();
    }
    "UNIT".to_owned()
}

#[seeder]
pub async fn valery_catalog() -> laravel::Result<()> {
    let created = timestamp(TS_2026_01_01_08);
    let price_types = vec![
        PriceTypeRow {
            id: seed_id("valery.price-type.minimo"),
            name: "Minimo".into(),
            description: Some("Precio minimo (detal)".into()),
            active: true,
            created_at: created.clone(),
            updated_at: created.clone(),
        },
        PriceTypeRow {
            id: seed_id("valery.price-type.mayor"),
            name: "Mayor".into(),
            description: Some("Precio al mayor".into()),
            active: true,
            created_at: created.clone(),
            updated_at: created.clone(),
        },
        PriceTypeRow {
            id: seed_id("valery.price-type.maximo"),
            name: "Maximo".into(),
            description: Some("Precio maximo de lista".into()),
            active: true,
            created_at: created.clone(),
            updated_at: created.clone(),
        },
        PriceTypeRow {
            id: seed_id("valery.price-type.oferta"),
            name: "Oferta".into(),
            description: Some("Precio de oferta".into()),
            active: true,
            created_at: created.clone(),
            updated_at: created.clone(),
        },
    ];
    db::query!(
        "INSERT INTO price_types (id, name, description, active, created_at, updated_at)
         VALUES {...price_types(id, name, description, active, created_at, updated_at)}
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;

    let category_rows = load(include_bytes!("categories.csv.gz"));
    let categories: Vec<CategoryRow> = category_rows
        .iter()
        .filter(|row| !text(row, 0).is_empty())
        .map(|row| {
            let code = text(row, 0);
            let name = trim(&or_default(text(row, 1), &format!("CATEGORIA {code}")), 100);
            CategoryRow {
                id: seed_id(&format!("valery.category.{code}")),
                name,
                description: Some(format!("Valery departamento {code}")),
                active: true,
                created_at: created.clone(),
                updated_at: created.clone(),
            }
        })
        .collect();
    for chunk in categories.chunks(500) {
        db::query!(
            "INSERT INTO categories (id, name, description, active, created_at, updated_at)
             VALUES {...chunk(id, name, description, active, created_at, updated_at)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    let warehouse_rows = load(include_bytes!("warehouses.csv.gz"));
    let warehouses: Vec<WarehouseRow> = warehouse_rows
        .iter()
        .filter(|row| !trim(text(row, 0), 50).is_empty())
        .map(|row| {
            let code = trim(text(row, 0), 50);
            WarehouseRow {
                id: seed_id(&format!("valery.warehouse.{code}")),
                code: code.clone(),
                name: trim(&or_default(text(row, 1), &format!("ALMACEN {code}")), 100),
                address: "Sector Centro, Municipio Tubores".into(),
                state: Some("Nueva Esparta".into()),
                municipality: Some("Tubores".into()),
                postal_code: Some("6301".into()),
                active: true,
                created_at: created.clone(),
                updated_at: created.clone(),
            }
        })
        .collect();
    for chunk in warehouses.chunks(500) {
        db::query!(
            "INSERT INTO warehouses (id, code, name, address, state, municipality, postal_code, active, created_at, updated_at)
             VALUES {...chunk(id, code, name, address, state, municipality, postal_code, active, created_at, updated_at)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[seeder]
pub async fn valery_products() -> laravel::Result<()> {
    let created = timestamp(TS_2026_01_01_08);
    let category_codes: std::collections::HashSet<String> =
        load(include_bytes!("categories.csv.gz"))
            .iter()
            .map(|row| text(row, 0).to_owned())
            .filter(|code| !code.is_empty())
            .collect();
    let generic = seed_id("valery.category.00");
    let rows = load(include_bytes!("products.csv.gz"));
    let products: Vec<ProductRow> = rows
        .iter()
        .filter_map(|row| {
            let code = trim(text(row, 0), 50);
            if code.is_empty() {
                return None;
            }
            let cat_code = text(row, 3);
            let category_id = if !cat_code.is_empty() && category_codes.contains(cat_code) {
                seed_id(&format!("valery.category.{cat_code}"))
            } else {
                generic
            };
            let name = trim(&or_default(text(row, 2), &code), 200);
            let description = trim(text(row, 6), 500);
            Some(ProductRow {
                id: seed_id(&format!("valery.product.{code}")),
                code: code.clone(),
                name,
                description: if description.is_empty() { None } else { Some(description) },
                category_id,
                composite: text(row, 1).eq_ignore_ascii_case("C"),
                base_unit: base_unit(&code),
                active: !text(row, 4).eq_ignore_ascii_case("I"),
                purchase_price: Some(money(row, 5)),
                created_at: created.clone(),
                updated_at: created.clone(),
            })
        })
        .collect();
    for chunk in products.chunks(500) {
        db::query!(
            "INSERT INTO products (id, code, name, description, category_id, composite, base_unit, active, purchase_price, created_at, updated_at)
             VALUES {...chunk(id, code, name, description, category_id, composite, base_unit, active, purchase_price, created_at, updated_at)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[seeder]
pub async fn valery_prices() -> laravel::Result<()> {
    let product_codes: std::collections::HashSet<String> =
        load(include_bytes!("products.csv.gz"))
            .iter()
            .map(|row| trim(text(row, 0), 50))
            .filter(|code| !code.is_empty())
            .collect();
    let rows = load(include_bytes!("prices.csv.gz"));
    let mut prices: Vec<ProductPriceRow> = Vec::new();
    for row in &rows {
        let code = text(row, 0);
        if code.is_empty() || !product_codes.contains(code) {
            continue;
        }
        let product_id = seed_id(&format!("valery.product.{code}"));
        let entries = [
            ("minimo", money(row, 1)),
            ("mayor", money(row, 2)),
            ("maximo", money(row, 3)),
            ("oferta", money(row, 4)),
        ];
        for (key, price) in entries {
            if price > "0".parse::<Decimal>().unwrap() {
                prices.push(ProductPriceRow {
                    id: seed_id(&format!("valery.product-price.{code}.{key}")),
                    product_id,
                    price_type_id: seed_id(&format!("valery.price-type.{key}")),
                    price,
                });
            }
        }
    }
    for chunk in prices.chunks(500) {
        db::query!(
            "INSERT INTO product_prices (id, product_id, price_type_id, price)
             VALUES {...chunk(id, product_id, price_type_id, price)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[seeder]
pub async fn valery_stock() -> laravel::Result<()> {
    let created = timestamp(TS_2025_12_31_23);
    let product_codes: std::collections::HashSet<String> =
        load(include_bytes!("products.csv.gz"))
            .iter()
            .map(|row| trim(text(row, 0), 50))
            .filter(|code| !code.is_empty())
            .collect();
    let warehouse_codes: std::collections::HashSet<String> =
        load(include_bytes!("warehouses.csv.gz"))
            .iter()
            .map(|row| trim(text(row, 0), 50))
            .filter(|code| !code.is_empty())
            .collect();
    let rows = load(include_bytes!("stock.csv.gz"));
    let mut stocks = Vec::new();
    let mut movements = Vec::new();
    let zero = "0".parse::<Decimal>().unwrap();
    for row in &rows {
        let product_code = text(row, 0);
        let warehouse_code = text(row, 1);
        let quantity = decimal(row, 2).round(4);
        if product_code.is_empty()
            || warehouse_code.is_empty()
            || quantity == zero
            || !product_codes.contains(product_code)
            || !warehouse_codes.contains(warehouse_code)
        {
            continue;
        }
        let product_id = seed_id(&format!("valery.product.{product_code}"));
        let warehouse_id = seed_id(&format!("valery.warehouse.{warehouse_code}"));
        stocks.push(StockRow {
            id: seed_id(&format!("valery.warehouse-stock.{product_code}.{warehouse_code}")),
            warehouse_id,
            product_id,
            quantity: quantity.clone(),
            reserved: zero.clone(),
            last_movement_at: created.clone(),
            updated_at: created.clone(),
        });
        let negative = quantity < zero;
        let abs_quantity = if negative {
            zero.clone() - quantity.clone()
        } else {
            quantity.clone()
        };
        movements.push(MovementRow {
            id: seed_id(&format!("valery.stock-movement.{product_code}.{warehouse_code}")),
            warehouse_id,
            product_id,
            movement_type: if negative { "ADJUSTMENT" } else { "ENTRY" }.to_owned(),
            quantity: abs_quantity,
            previous_stock: zero.clone(),
            new_stock: quantity,
            reference_type: "MANUAL".into(),
            reference_number: "VALERY".into(),
            notes: "Carga inicial de existencias Valery".into(),
            created_at: created.clone(),
        });
    }
    for chunk in stocks.chunks(500) {
        db::query!(
            "INSERT INTO warehouse_stock (id, warehouse_id, product_id, quantity, reserved, last_movement_at, updated_at)
             VALUES {...chunk(id, warehouse_id, product_id, quantity, reserved, last_movement_at, updated_at)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    for chunk in movements.chunks(500) {
        db::query!(
            "INSERT INTO stock_movements (id, warehouse_id, product_id, movement_type, quantity, previous_stock, new_stock, reference_type, reference_number, notes, created_at)
             VALUES {...chunk(id, warehouse_id, product_id, movement_type, quantity, previous_stock, new_stock, reference_type, reference_number, notes, created_at)}
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[allow(dead_code)]
fn _keep_imports(_: fn(&str) -> i32) {}
