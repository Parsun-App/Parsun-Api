use laravel::db;
use laravel::numeric::Decimal;
use uuid::Uuid;

use super::{
    TS, category_alimentos, category_bebidas, dec, id, price_type_detal, price_type_mayor, product_aceite,
    product_agua, product_arroz, product_combo, product_refresco, ts,
};

async fn insert_product(
    product_id: Uuid,
    code: &str,
    name: &str,
    description: Option<String>,
    category_id: Uuid,
    composite: bool,
    purchase_price: Option<Decimal>,
) -> laravel::Result<()> {
    let created_at = ts(TS);
    let updated_at = ts(TS);
    db::query!(
        "INSERT INTO products (id, code, name, description, category_id, composite, base_unit, sell_by_lot,
                               purchase_price, active, created_at, updated_at)
         VALUES ({product_id}, {code}, {name}, {description}, {category_id}, {composite}, 'UNIT', false,
                 {purchase_price}, true, {created_at}, {updated_at})
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

pub async fn seed() -> laravel::Result<()> {
    for (price_type_id, name, description) in [
        (price_type_detal(), "Detal", "Precio de venta detal"),
        (price_type_mayor(), "Mayor", "Precio de venta al mayor"),
    ] {
        let created_at = ts(TS);
        let updated_at = ts(TS);
        db::query!(
            "INSERT INTO price_types (id, name, description, active, created_at, updated_at)
             VALUES ({price_type_id}, {name}, {description}, true, {created_at}, {updated_at})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    insert_product(
        product_arroz(),
        "BASE-001",
        "Arroz Premium 1kg",
        Some("Arroz blanco de grano largo".to_owned()),
        category_alimentos(),
        false,
        Some(dec("8.50")),
    )
    .await?;
    insert_product(
        product_aceite(),
        "BASE-002",
        "Aceite Vegetal 1L",
        Some("Aceite vegetal refinado".to_owned()),
        category_alimentos(),
        false,
        Some(dec("12.00")),
    )
    .await?;
    insert_product(
        product_refresco(),
        "BASE-003",
        "Refresco Cola 2L",
        Some("Bebida gaseosa de cola".to_owned()),
        category_bebidas(),
        false,
        Some(dec("9.50")),
    )
    .await?;
    insert_product(
        product_agua(),
        "BASE-004",
        "Agua Mineral 500ml",
        Some("Agua mineral sin gas".to_owned()),
        category_bebidas(),
        false,
        Some(dec("3.50")),
    )
    .await?;
    insert_product(
        product_combo(),
        "BASE-100",
        "Combo Desayuno",
        Some("Combo de arroz y aceite".to_owned()),
        category_alimentos(),
        true,
        None,
    )
    .await?;

    for (key, component_id, quantity) in [
        ("arroz", product_arroz(), "1.0000"),
        ("aceite", product_aceite(), "1.0000"),
    ] {
        let component_row_id = id(&format!("base.product-component.{key}"));
        let parent_product_id = product_combo();
        let quantity = dec(quantity);
        db::query!(
            "INSERT INTO product_components (id, parent_product_id, component_product_id, quantity)
             VALUES ({component_row_id}, {parent_product_id}, {component_id}, {quantity})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
    }

    let prices = [
        (product_arroz(), "arroz", "12.50", "11.00"),
        (product_aceite(), "aceite", "17.00", "15.50"),
        (product_refresco(), "refresco", "14.00", "12.50"),
        (product_agua(), "agua", "5.00", "4.25"),
        (product_combo(), "combo", "29.00", "26.50"),
    ];
    for (product_id, key, detal, mayor) in prices {
        for (price_type_id, kind, amount) in [
            (price_type_detal(), "detal", detal),
            (price_type_mayor(), "mayor", mayor),
        ] {
            let price_row_id = id(&format!("base.product-price.{key}.{kind}"));
            let price = dec(amount);
            db::query!(
                "INSERT INTO product_prices (id, product_id, price_type_id, price)
                 VALUES ({price_row_id}, {product_id}, {price_type_id}, {price})
                 ON CONFLICT DO NOTHING"
            )
            .insert()
            .await?;
        }
    }
    Ok(())
}
