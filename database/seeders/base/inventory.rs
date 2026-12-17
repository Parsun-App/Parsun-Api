use laravel::db;
use uuid::Uuid;

use super::{
    TS, dec, id, product_aceite, product_agua, product_arroz, product_refresco, purchase_main, ts,
    warehouse_main, warehouse_secondary,
};

async fn insert_stock(
    key: &str,
    warehouse_id: Uuid,
    product_id: Uuid,
    quantity: &str,
    minimum_stock: &str,
) -> laravel::Result<()> {
    let stock_id = id(&format!("base.stock.{key}"));
    let quantity = dec(quantity);
    let reserved = dec("0.0000");
    let minimum_stock = dec(minimum_stock);
    let last_movement_at = ts(TS);
    let updated_at = ts(TS);
    db::query!(
        "INSERT INTO warehouse_stock (id, warehouse_id, product_id, quantity, reserved, last_movement_at,
                                      updated_at, minimum_stock)
         VALUES ({stock_id}, {warehouse_id}, {product_id}, {quantity}, {reserved}, {last_movement_at},
                 {updated_at}, {minimum_stock})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

async fn insert_entry_movement(
    key: &str,
    product_id: Uuid,
    quantity: &str,
) -> laravel::Result<()> {
    let movement_id = id(&format!("base.stock-movement.{key}"));
    let warehouse_id = warehouse_main();
    let quantity = dec(quantity);
    let previous_stock = dec("0.0000");
    let new_stock = quantity.clone();
    let reference_type = "PURCHASE";
    let reference_id = Some(purchase_main());
    let reference_number = Some("COMP-2026-0001".to_owned());
    let created_at = ts(TS);
    db::query!(
        "INSERT INTO stock_movements (id, warehouse_id, product_id, movement_type, quantity, previous_stock,
                                      new_stock, reference_type, reference_id, reference_number, created_at)
         VALUES ({movement_id}, {warehouse_id}, {product_id}, 'ENTRY', {quantity}, {previous_stock},
                 {new_stock}, {reference_type}, {reference_id}, {reference_number}, {created_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn seed() -> laravel::Result<()> {
    for (warehouse_id, code, name, address, state, municipality, postal_code) in [
        (
            warehouse_main(),
            "WH-MAIN",
            "Almacen Principal",
            "Av. Principal, Galpon 1, Caracas",
            "Distrito Capital",
            "Libertador",
            "1010",
        ),
        (
            warehouse_secondary(),
            "WH-SEC",
            "Almacen Secundario",
            "Zona Industrial, Galpon 2, Valencia",
            "Carabobo",
            "Valencia",
            "2001",
        ),
    ] {
        let created_at = ts(TS);
        let updated_at = ts(TS);
        db::query!(
            "INSERT INTO warehouses (id, code, name, address, state, municipality, postal_code, active,
                                    created_at, updated_at)
             VALUES ({warehouse_id}, {code}, {name}, {address}, {state}, {municipality}, {postal_code}, true,
                     {created_at}, {updated_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    for (key, product_id, quantity, minimum_stock) in [
        ("arroz", product_arroz(), "100.0000", "10.0000"),
        ("aceite", product_aceite(), "60.0000", "5.0000"),
        ("refresco", product_refresco(), "80.0000", "10.0000"),
        ("agua", product_agua(), "120.0000", "20.0000"),
    ] {
        let stock_key = format!("main.{key}");
        insert_stock(
            &stock_key,
            warehouse_main(),
            product_id,
            quantity,
            minimum_stock,
        )
        .await?;
    }
    insert_stock(
        "secondary.arroz",
        warehouse_secondary(),
        product_arroz(),
        "25.0000",
        "5.0000",
    )
    .await?;
    insert_stock(
        "secondary.agua",
        warehouse_secondary(),
        product_agua(),
        "40.0000",
        "10.0000",
    )
    .await?;

    for (key, product_id, quantity) in [
        ("arroz", product_arroz(), "100.0000"),
        ("refresco", product_refresco(), "80.0000"),
    ] {
        insert_entry_movement(key, product_id, quantity).await?;
    }
    Ok(())
}
