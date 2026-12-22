use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{OrderProductInfo, Product};
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::entities::{ProductOrderRow, ProductRow};

fn to_domain(row: ProductRow) -> Product {
    Product {
        id: row.id,
        code: row.code,
        name: row.name,
        description: row.description,
        category_id: row.category_id,
        category_name: row.category_name,
        active: row.active,
        photo: row.photo,
        price: row.price,
        available_stock: row.available_stock,
    }
}

pub async fn product_accessible(customer_id: Uuid, product_id: Uuid) -> Result<bool, PortalError> {
    let exists: Option<bool> = db::query!(
        "SELECT EXISTS(
            SELECT 1 FROM warehouse_stock ws
            WHERE ws.product_id = {product_id}
              AND ws.warehouse_id IN (SELECT warehouse_id FROM customer_warehouse_access WHERE customer_id = {customer_id})
              AND (ws.quantity - ws.reserved) > 0
        )"
    )
    .scalar::<bool>()
    .await?;
    Ok(exists.unwrap_or(false))
}

pub async fn find_product_for_order(product_id: Uuid) -> Result<Option<OrderProductInfo>, PortalError> {
    let row: Option<ProductOrderRow> = db::query!(
        "SELECT id, code, name, category_id, sell_by_lot, lot_type, units_per_lot
         FROM products WHERE id = {product_id}"
    )
    .select_one_as()
    .await?;
    Ok(row.map(|row| OrderProductInfo {
        id: row.id,
        code: row.code,
        name: row.name,
        category_id: row.category_id,
        sell_by_lot: row.sell_by_lot,
        lot_type: row.lot_type,
        units_per_lot: row.units_per_lot,
    }))
}

pub async fn list_products(
    customer_id: Uuid,
    search: Option<&str>,
    category_id: Option<Uuid>,
    page: i64,
    size: i64,
) -> Result<(Vec<Product>, i64), PortalError> {
    let search = search.map(str::to_owned);
    let connection = db::default_connection()?;
    let where_sql = "WHERE p.active = true
        AND ($2::text IS NULL OR p.name ILIKE '%' || $2 || '%' OR p.code ILIKE '%' || $2 || '%')
        AND ($3::uuid IS NULL OR p.category_id = $3)
        AND EXISTS (
            SELECT 1 FROM warehouse_stock ws
            WHERE ws.product_id = p.id
              AND ws.warehouse_id IN (SELECT warehouse_id FROM customer_warehouse_access WHERE customer_id = $1)
              AND (ws.quantity - ws.reserved) > 0
        )";

    let count_sql = format!("SELECT COUNT(*) FROM products p JOIN categories c ON c.id = p.category_id {where_sql}");
    let total: i64 = connection
        .query(AssertSqlSafe(count_sql))
        .bind(customer_id)
        .bind(search.clone())
        .bind(category_id)
        .scalar::<i64>()
        .await?
        .unwrap_or(0);

    let offset = page * size;
    let rows_sql = format!(
        "SELECT p.id, p.code, p.name, p.description, p.category_id, c.name AS category_name,
                p.active, p.photo,
                COALESCE(pp.price, p.purchase_price, 0) AS price,
                COALESCE((
                    SELECT SUM(ws.quantity - ws.reserved) FROM warehouse_stock ws
                    WHERE ws.product_id = p.id
                      AND ws.warehouse_id IN (SELECT warehouse_id FROM customer_warehouse_access WHERE customer_id = $1)
                ), 0) AS available_stock
         FROM products p
         JOIN categories c ON c.id = p.category_id
         LEFT JOIN customers cu ON cu.id = $1
         LEFT JOIN product_prices pp ON pp.product_id = p.id AND pp.price_type_id = cu.price_type_id
         {where_sql}
         ORDER BY CASE WHEN $2::text IS NOT NULL AND (p.name ILIKE $2 || '%' OR p.code ILIKE $2 || '%') THEN 0 ELSE 1 END,
             p.name ASC
         LIMIT $4 OFFSET $5"
    );
    let rows: Vec<ProductRow> = connection
        .query(AssertSqlSafe(rows_sql))
        .bind(customer_id)
        .bind(search)
        .bind(category_id)
        .bind(size)
        .bind(offset)
        .select_as()
        .await?;
    Ok((rows.into_iter().map(to_domain).collect(), total))
}

pub async fn list_catalog_products(
    customer_id: Uuid,
    category_ids: Option<&[Uuid]>,
) -> Result<Vec<Product>, PortalError> {
    let connection = db::default_connection()?;
    let mut sql = String::from(
        "SELECT p.id, p.code, p.name, p.description, p.category_id, c.name AS category_name,
                p.active, p.photo,
                COALESCE(pp.price, p.purchase_price, 0) AS price,
                COALESCE((
                    SELECT SUM(ws.quantity - ws.reserved) FROM warehouse_stock ws
                    WHERE ws.product_id = p.id
                      AND ws.warehouse_id IN (SELECT warehouse_id FROM customer_warehouse_access WHERE customer_id = $1)
                ), 0) AS available_stock
         FROM products p
         JOIN categories c ON c.id = p.category_id
         LEFT JOIN customers cu ON cu.id = $1
         LEFT JOIN product_prices pp ON pp.product_id = p.id AND pp.price_type_id = cu.price_type_id
         WHERE p.active = true
           AND EXISTS (
               SELECT 1 FROM warehouse_stock ws
               WHERE ws.product_id = p.id
                 AND ws.warehouse_id IN (SELECT warehouse_id FROM customer_warehouse_access WHERE customer_id = $1)
                 AND (ws.quantity - ws.reserved) > 0
           )",
    );
    let ids: Vec<Uuid> = category_ids
        .map(|values| values.to_vec())
        .unwrap_or_default();
    if !ids.is_empty() {
        let placeholders: Vec<String> = (0..ids.len()).map(|index| format!("${}", index + 2)).collect();
        sql.push_str(&format!(" AND p.category_id IN ({})", placeholders.join(", ")));
    }
    sql.push_str(" ORDER BY p.name ASC");
    let mut query = connection.query(AssertSqlSafe(sql));
    query = query.bind(customer_id);
    for id in ids {
        query = query.bind(id);
    }
    let rows: Vec<ProductRow> = query.select_as().await?;
    Ok(rows.into_iter().map(to_domain).collect())
}
