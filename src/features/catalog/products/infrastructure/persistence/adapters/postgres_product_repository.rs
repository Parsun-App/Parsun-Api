use std::collections::{HashMap, HashSet};

use laravel::db::{self, AssertSqlSafe};
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::entity::product_component::ProductComponent;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::{
    ProductListFilters, ProductListRow, ProductOrderFilters, ProductRepository, StockRecord,
};
use crate::features::catalog::products::domain::valueobjects::product_price::ProductPrice;

const COMPANY_ID: &str = "92000000-0000-0000-0000-000000000001";

const PRODUCT_COLUMNS: &str = "p.id, p.code, p.name, p.description, p.category_id, p.composite,
    p.base_unit, p.sell_by_lot, p.lot_type, p.units_per_lot, p.active, p.photo, p.purchase_price,
    to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
    to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at";

#[derive(Debug, db::FromRow)]
struct ProductRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    category_id: Uuid,
    composite: bool,
    base_unit: String,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    active: bool,
    photo: Option<String>,
    purchase_price: Option<Decimal>,
    created_at: String,
    updated_at: String,
}

impl ProductRow {
    fn into_domain(
        self,
        components: Vec<ProductComponent>,
        prices: Vec<ProductPrice>,
    ) -> Product {
        Product::reconstitute(
            self.id,
            self.code,
            self.name,
            self.description,
            self.category_id,
            self.composite,
            self.base_unit,
            self.sell_by_lot,
            self.lot_type,
            self.units_per_lot,
            self.active,
            self.photo,
            self.purchase_price,
            components,
            prices,
            self.created_at,
            self.updated_at,
        )
    }
}

#[derive(Debug, db::FromRow)]
struct ProductListQueryRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    category_id: Uuid,
    composite: bool,
    base_unit: String,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    active: bool,
    photo: Option<String>,
    purchase_price: Option<Decimal>,
    created_at: String,
    updated_at: String,
    category_name: String,
}

impl ProductListQueryRow {
    fn into_domain(self, prices: Vec<ProductPrice>) -> Product {
        Product::reconstitute(
            self.id,
            self.code,
            self.name,
            self.description,
            self.category_id,
            self.composite,
            self.base_unit,
            self.sell_by_lot,
            self.lot_type,
            self.units_per_lot,
            self.active,
            self.photo,
            self.purchase_price,
            Vec::new(),
            prices,
            self.created_at,
            self.updated_at,
        )
    }
}

#[derive(Debug, db::FromRow)]
struct ComponentRow {
    id: Uuid,
    parent_product_id: Uuid,
    component_product_id: Uuid,
    quantity: Decimal,
}

#[derive(Debug, db::FromRow)]
struct PriceRow {
    id: Uuid,
    product_id: Uuid,
    price_type_id: Uuid,
    price: Decimal,
    profit_margin: Option<Decimal>,
}

#[derive(Debug, db::FromRow)]
struct IdRow {
    id: Uuid,
}

#[derive(Debug, db::FromRow)]
struct StockRow {
    warehouse_id: Uuid,
    warehouse_code: Option<String>,
    warehouse_name: String,
    warehouse_exists: bool,
    quantity: Decimal,
    reserved: Decimal,
    available: Decimal,
    minimum_stock: Decimal,
    last_movement_at: Option<String>,
}

#[derive(Debug, db::FromRow)]
struct SettingsRow {
    units_enabled: bool,
    sell_by_lot_enabled: bool,
}

#[derive(Debug, db::FromRow)]
struct UnitSettingRow {
    unit_code: String,
    enabled: bool,
}

#[derive(Debug, db::FromRow)]
struct CustomerRow {
    price_type_id: Option<Uuid>,
}

#[derive(Clone)]
enum Bind {
    Text(Option<String>),
    Bool(Option<bool>),
    Uuid(Uuid),
    UuidOpt(Option<Uuid>),
    Int(i64),
}

fn apply_binds<'c>(mut query: db::Query<'c>, binds: Vec<Bind>) -> db::Query<'c> {
    for value in binds {
        query = match value {
            Bind::Text(value) => query.bind(value),
            Bind::Bool(value) => query.bind(value),
            Bind::Uuid(value) => query.bind(value),
            Bind::UuidOpt(value) => query.bind(value),
            Bind::Int(value) => query.bind(value),
        };
    }
    query
}

fn next_param(binds: &mut Vec<Bind>, value: Bind) -> String {
    binds.push(value);
    format!("${}", binds.len())
}

fn in_clause(binds: &mut Vec<Bind>, ids: &HashSet<Uuid>) -> String {
    let placeholders = ids
        .iter()
        .map(|id| next_param(binds, Bind::Uuid(*id)))
        .collect::<Vec<_>>();
    placeholders.join(", ")
}

fn in_clause_slice(binds: &mut Vec<Bind>, ids: &[Uuid]) -> String {
    let placeholders = ids
        .iter()
        .map(|id| next_param(binds, Bind::Uuid(*id)))
        .collect::<Vec<_>>();
    placeholders.join(", ")
}

#[derive(Clone, Default)]
pub struct PostgresProductRepository;

impl PostgresProductRepository {
    pub fn new() -> Self {
        Self
    }

    async fn load_components(&self, product_id: Uuid) -> Result<Vec<ProductComponent>, ProductError> {
        let rows: Vec<ComponentRow> = db::query!(
            "SELECT id, parent_product_id, component_product_id, quantity
             FROM product_components WHERE parent_product_id = {product_id}"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                ProductComponent::reconstitute(
                    row.id,
                    row.parent_product_id,
                    row.component_product_id,
                    row.quantity,
                )
            })
            .collect())
    }

    async fn load_prices(&self, product_id: Uuid) -> Result<Vec<ProductPrice>, ProductError> {
        let rows: Vec<PriceRow> = db::query!(
            "SELECT id, product_id, price_type_id, price, profit_margin
             FROM product_prices WHERE product_id = {product_id}"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                ProductPrice::reconstitute(
                    row.id,
                    row.price_type_id,
                    row.price,
                    row.profit_margin,
                )
            })
            .collect())
    }

    async fn load_prices_for_products(
        &self,
        product_ids: &[Uuid],
    ) -> Result<HashMap<Uuid, Vec<ProductPrice>>, ProductError> {
        if product_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut binds = Vec::new();
        let clause = in_clause_slice(&mut binds, product_ids);
        let sql = format!(
            "SELECT id, product_id, price_type_id, price, profit_margin
             FROM product_prices WHERE product_id IN ({clause})"
        );
        let connection = db::default_connection()?;
        let rows: Vec<PriceRow> = apply_binds(connection.query(AssertSqlSafe(sql)), binds)
            .select_as()
            .await?;
        let mut map: HashMap<Uuid, Vec<ProductPrice>> = HashMap::new();
        for row in rows {
            map.entry(row.product_id).or_default().push(
                ProductPrice::reconstitute(
                    row.id,
                    row.price_type_id,
                    row.price,
                    row.profit_margin,
                ),
            );
        }
        Ok(map)
    }

    async fn insert_components(
        &self,
        parent_id: Uuid,
        components: &[ProductComponent],
    ) -> Result<(), ProductError> {
        for component in components {
            let id = component.id();
            let component_product_id = component.component_product_id();
            let quantity = component.quantity().clone();
            db::query!(
                "INSERT INTO product_components (id, parent_product_id, component_product_id, quantity)
                 VALUES ({id}, {parent_id}, {component_product_id}, {quantity})"
            )
            .insert()
            .await?;
        }
        Ok(())
    }

    async fn insert_prices(
        &self,
        product_id: Uuid,
        prices: &[ProductPrice],
    ) -> Result<(), ProductError> {
        if prices.is_empty() {
            return Ok(());
        }
        let price_type_ids = prices
            .iter()
            .map(ProductPrice::price_type_id)
            .collect::<Vec<_>>();
        let existing = self.existing_price_type_ids(&price_type_ids).await?;
        for price in prices {
            if !existing.contains(&price.price_type_id()) {
                continue;
            }
            let id = price.id().unwrap_or_else(Uuid::new_v4);
            let price_type_id = price.price_type_id();
            let amount = price.price().clone();
            let profit_margin = price.profit_margin().cloned();
            db::query!(
                "INSERT INTO product_prices (id, product_id, price_type_id, price, profit_margin)
                 VALUES ({id}, {product_id}, {price_type_id}, {amount}, {profit_margin})"
            )
            .insert()
            .await?;
        }
        Ok(())
    }
}

impl ProductRepository for PostgresProductRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Product>, ProductError> {
        let row: Option<ProductRow> = db::query!(
            "SELECT p.id, p.code, p.name, p.description, p.category_id, p.composite,
                    p.base_unit, p.sell_by_lot, p.lot_type, p.units_per_lot, p.active, p.photo,
                    p.purchase_price,
                    to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM products p WHERE p.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let components = self.load_components(id).await?;
        let prices = self.load_prices(id).await?;
        Ok(Some(row.into_domain(components, prices)))
    }

    async fn insert(&self, product: &Product) -> Result<Product, ProductError> {
        let id = product.id();
        let code = product.code().to_owned();
        let name = product.name().to_owned();
        let description = product.description().map(str::to_owned);
        let category_id = product.category_id();
        let composite = product.composite();
        let base_unit = product.base_unit().to_owned();
        let sell_by_lot = product.sell_by_lot();
        let lot_type = product.lot_type().map(str::to_owned);
        let units_per_lot = product.units_per_lot();
        let active = product.active();
        let photo = product.photo().map(str::to_owned);
        let purchase_price = product.purchase_price().cloned();
        let row: Option<ProductRow> = db::query!(
            "INSERT INTO products (id, code, name, description, category_id, composite, base_unit,
                                   sell_by_lot, lot_type, units_per_lot, active, photo, purchase_price)
             VALUES ({id}, {code}, {name}, {description}, {category_id}, {composite}, {base_unit},
                     {sell_by_lot}, {lot_type}, {units_per_lot}, {active}, {photo}, {purchase_price})
             RETURNING id, code, name, description, category_id, composite, base_unit, sell_by_lot,
                       lot_type, units_per_lot, active, photo, purchase_price,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .insert_returning_as()
        .await?;
        let row = row.ok_or_else(|| ProductError::Infrastructure("Unable to create product".into()))?;
        self.insert_components(id, product.components()).await?;
        self.insert_prices(id, product.product_prices()).await?;
        let components = self.load_components(id).await?;
        let prices = self.load_prices(id).await?;
        Ok(row.into_domain(components, prices))
    }

    async fn update(&self, product: &Product) -> Result<Product, ProductError> {
        let id = product.id();
        let name = product.name().to_owned();
        let description = product.description().map(str::to_owned);
        let category_id = product.category_id();
        let composite = product.composite();
        let base_unit = product.base_unit().to_owned();
        let sell_by_lot = product.sell_by_lot();
        let lot_type = product.lot_type().map(str::to_owned);
        let units_per_lot = product.units_per_lot();
        let active = product.active();
        let photo = product.photo().map(str::to_owned);
        let purchase_price = product.purchase_price().cloned();
        let row: Option<ProductRow> = db::query!(
            "UPDATE products
             SET name = {name}, description = {description}, category_id = {category_id},
                 composite = {composite}, base_unit = {base_unit}, sell_by_lot = {sell_by_lot},
                 lot_type = {lot_type}, units_per_lot = {units_per_lot}, active = {active},
                 photo = {photo}, purchase_price = {purchase_price}, updated_at = CURRENT_TIMESTAMP
             WHERE id = {id}
             RETURNING id, code, name, description, category_id, composite, base_unit, sell_by_lot,
                       lot_type, units_per_lot, active, photo, purchase_price,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .update_returning_as()
        .await?;
        let row = row.ok_or(ProductError::NotFound(id))?;
        db::query!("DELETE FROM product_components WHERE parent_product_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM product_prices WHERE product_id = {id}")
            .delete()
            .await?;
        self.insert_components(id, product.components()).await?;
        self.insert_prices(id, product.product_prices()).await?;
        let components = self.load_components(id).await?;
        let prices = self.load_prices(id).await?;
        Ok(row.into_domain(components, prices))
    }

    async fn delete(&self, id: Uuid) -> Result<(), ProductError> {
        let references: i64 = db::query!(
            "SELECT (SELECT COUNT(*) FROM order_lines WHERE product_id = {id})
                  + (SELECT COUNT(*) FROM invoice_lines WHERE product_id = {id})
                  + (SELECT COUNT(*) FROM return_lines WHERE product_id = {id})
                  + (SELECT COUNT(*) FROM warehouse_stock WHERE product_id = {id})
                  + (SELECT COUNT(*) FROM stock_movements WHERE product_id = {id})"
        )
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
        if references > 0 {
            return Err(ProductError::HasAssociatedRecords(id));
        }
        db::query!(
            "DELETE FROM product_components WHERE parent_product_id = {id} OR component_product_id = {id}"
        )
        .delete()
        .await?;
        let result = db::query!("DELETE FROM products WHERE id = {id}").delete().await;
        if result.is_err() {
            return Err(ProductError::HasAssociatedRecords(id));
        }
        Ok(())
    }

    async fn exists_by_code(&self, code: &str, exclude: Option<Uuid>) -> Result<bool, ProductError> {
        let code = code.to_owned();
        let count: i64 = match exclude {
            Some(exclude) => db::query!(
                "SELECT COUNT(*) FROM products WHERE code = {code} AND id <> {exclude}"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
            None => db::query!(
                "SELECT COUNT(*) FROM products WHERE code = {code}"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or(0),
        };
        Ok(count > 0)
    }

    async fn generate_next_code(&self) -> Result<String, ProductError> {
        let id: i64 = db::query!("INSERT INTO product_code_sequence DEFAULT VALUES RETURNING id")
            .insert_returning_id()
            .await?
            .unwrap_or(0);
        Ok(format!("PRD-{id:05}"))
    }

    async fn delete_component_references_by_product_id(
        &self,
        product_id: Uuid,
    ) -> Result<(), ProductError> {
        db::query!("DELETE FROM product_components WHERE component_product_id = {product_id}")
            .delete()
            .await?;
        Ok(())
    }

    async fn find_external_reference_ids(
        &self,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let mut binds = Vec::new();
        let clause = in_clause_slice(&mut binds, ids);
        let sql = format!(
            "SELECT product_id AS id FROM order_lines WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM invoice_lines WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM return_lines WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM warehouse_stock WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM stock_movements WHERE product_id IN ({clause})"
        );
        let connection = db::default_connection()?;
        let rows: Vec<IdRow> = apply_binds(connection.query(AssertSqlSafe(sql)), binds)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn find_ids_with_references(
        &self,
        ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let mut binds = Vec::new();
        let clause = in_clause_slice(&mut binds, ids);
        let sql = format!(
            "SELECT component_product_id AS id FROM product_components WHERE component_product_id IN ({clause})
             UNION SELECT product_id AS id FROM order_lines WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM invoice_lines WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM return_lines WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM warehouse_stock WHERE product_id IN ({clause})
             UNION SELECT product_id AS id FROM stock_movements WHERE product_id IN ({clause})"
        );
        let connection = db::default_connection()?;
        let rows: Vec<IdRow> = apply_binds(connection.query(AssertSqlSafe(sql)), binds)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn list_with_filters(
        &self,
        filters: ProductListFilters,
    ) -> Result<(Vec<ProductListRow>, i64), ProductError> {
        let mut conditions = String::new();
        let mut binds: Vec<Bind> = Vec::new();
        if let Some(search) = filters
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
        {
            let placeholder = next_param(&mut binds, Bind::Text(Some(search)));
            conditions.push_str(&format!(
                " AND (p.name ILIKE '%' || {placeholder} || '%' OR p.code ILIKE '%' || {placeholder} || '%')"
            ));
        }
        if let Some(category_id) = filters.category_id {
            let placeholder = next_param(&mut binds, Bind::UuidOpt(Some(category_id)));
            conditions.push_str(&format!(" AND p.category_id = {placeholder}"));
        }
        if let Some(active) = filters.active {
            let placeholder = next_param(&mut binds, Bind::Bool(Some(active)));
            conditions.push_str(&format!(" AND p.active = {placeholder}"));
        }
        if let Some(composite) = filters.composite {
            let placeholder = next_param(&mut binds, Bind::Bool(Some(composite)));
            conditions.push_str(&format!(" AND p.composite = {placeholder}"));
        }
        if let Some((ids, include)) = filters.low_stock_ids {
            if ids.is_empty() {
                if include {
                    return Ok((Vec::new(), 0));
                }
            } else {
                let clause = in_clause(&mut binds, &ids);
                let operator = if include { "IN" } else { "NOT IN" };
                conditions.push_str(&format!(" AND p.id {operator} ({clause})"));
            }
        }
        let order_column = match filters.order_by.as_str() {
            "code" => "p.code",
            "createdAt" => "p.created_at",
            "updatedAt" => "p.updated_at",
            _ => "p.name",
        };
        let direction = if filters.order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let connection = db::default_connection()?;
        let count_sql = format!(
            "SELECT COUNT(*) FROM products p WHERE 1 = 1{conditions}"
        );
        let total: i64 = apply_binds(connection.query(AssertSqlSafe(count_sql)), binds.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let limit_placeholder = next_param(&mut binds, Bind::Int(filters.size.max(1)));
        let offset_placeholder = next_param(&mut binds, Bind::Int(filters.page.max(0) * filters.size.max(1)));
        let rows_sql = format!(
            "SELECT {PRODUCT_COLUMNS}, COALESCE(c.name, '') AS category_name
             FROM products p LEFT JOIN categories c ON c.id = p.category_id
             WHERE 1 = 1{conditions}
             ORDER BY {order_column} {direction}, p.id ASC
             LIMIT {limit_placeholder} OFFSET {offset_placeholder}"
        );
        let rows: Vec<ProductListQueryRow> =
            apply_binds(connection.query(AssertSqlSafe(rows_sql)), binds)
                .select_as()
                .await?;
        let ids = rows.iter().map(|row| row.id).collect::<Vec<_>>();
        let mut prices = self.load_prices_for_products(&ids).await?;
        let result = rows
            .into_iter()
            .map(|row| {
                let row_prices = prices.remove(&row.id).unwrap_or_default();
                let category_name = row.category_name.clone();
                ProductListRow {
                    product: row.into_domain(row_prices),
                    category_name,
                }
            })
            .collect();
        Ok((result, total))
    }

    async fn list_for_order(
        &self,
        filters: ProductOrderFilters,
    ) -> Result<(Vec<ProductListRow>, i64), ProductError> {
        let mut conditions = String::from(" AND p.active = true");
        let mut binds: Vec<Bind> = Vec::new();
        if let Some(search) = filters
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
        {
            let placeholder = next_param(&mut binds, Bind::Text(Some(search)));
            conditions.push_str(&format!(
                " AND (p.name ILIKE '%' || {placeholder} || '%' OR p.code ILIKE '%' || {placeholder} || '%')"
            ));
        }
        if let Some(category_id) = filters.category_id {
            let placeholder = next_param(&mut binds, Bind::UuidOpt(Some(category_id)));
            conditions.push_str(&format!(" AND p.category_id = {placeholder}"));
        }
        if let Some(composite) = filters.composite {
            let placeholder = next_param(&mut binds, Bind::Bool(Some(composite)));
            conditions.push_str(&format!(" AND p.composite = {placeholder}"));
        }
        if let Some((ids, include)) = filters.product_ids_filter {
            if ids.is_empty() {
                if include {
                    return Ok((Vec::new(), 0));
                }
            } else {
                let clause = in_clause(&mut binds, &ids);
                let operator = if include { "IN" } else { "NOT IN" };
                conditions.push_str(&format!(" AND p.id {operator} ({clause})"));
            }
        }
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM products p WHERE 1 = 1{conditions}");
        let total: i64 = apply_binds(connection.query(AssertSqlSafe(count_sql)), binds.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let limit_placeholder = next_param(&mut binds, Bind::Int(filters.size.max(1)));
        let offset_placeholder = next_param(&mut binds, Bind::Int(filters.page.max(0) * filters.size.max(1)));
        let rows_sql = format!(
            "SELECT {PRODUCT_COLUMNS}, COALESCE(c.name, '') AS category_name
             FROM products p LEFT JOIN categories c ON c.id = p.category_id
             WHERE 1 = 1{conditions}
             ORDER BY p.name ASC, p.id ASC
             LIMIT {limit_placeholder} OFFSET {offset_placeholder}"
        );
        let rows: Vec<ProductListQueryRow> =
            apply_binds(connection.query(AssertSqlSafe(rows_sql)), binds)
                .select_as()
                .await?;
        let ids = rows.iter().map(|row| row.id).collect::<Vec<_>>();
        let mut prices = self.load_prices_for_products(&ids).await?;
        let result = rows
            .into_iter()
            .map(|row| {
                let row_prices = prices.remove(&row.id).unwrap_or_default();
                let category_name = row.category_name.clone();
                ProductListRow {
                    product: row.into_domain(row_prices),
                    category_name,
                }
            })
            .collect();
        Ok((result, total))
    }

    async fn find_low_stock_product_ids(&self) -> Result<HashSet<Uuid>, ProductError> {
        let rows: Vec<IdRow> = db::query!(
            "SELECT DISTINCT ws.product_id AS id FROM warehouse_stock ws
             WHERE ws.quantity > 0
               AND ((ws.minimum_stock > 0 AND ws.quantity <= ws.minimum_stock)
                    OR (ws.minimum_stock = 0 AND ws.quantity <= 5))"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn find_low_stock_ids_for_products(
        &self,
        product_ids: &[Uuid],
    ) -> Result<HashSet<Uuid>, ProductError> {
        if product_ids.is_empty() {
            return Ok(HashSet::new());
        }
        let mut binds = Vec::new();
        let clause = in_clause_slice(&mut binds, product_ids);
        let sql = format!(
            "SELECT DISTINCT ws.product_id AS id FROM warehouse_stock ws
             WHERE ws.product_id IN ({clause})
               AND ws.quantity > 0
               AND ((ws.minimum_stock > 0 AND ws.quantity <= ws.minimum_stock)
                    OR (ws.minimum_stock = 0 AND ws.quantity <= 5))"
        );
        let connection = db::default_connection()?;
        let rows: Vec<IdRow> = apply_binds(connection.query(AssertSqlSafe(sql)), binds)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn find_stock_by_product_id(
        &self,
        product_id: Uuid,
    ) -> Result<Vec<StockRecord>, ProductError> {
        let rows: Vec<StockRow> = db::query!(
            "SELECT ws.warehouse_id,
                    w.code AS warehouse_code,
                    COALESCE(w.name, 'Unknown') AS warehouse_name,
                    (w.id IS NOT NULL) AS warehouse_exists,
                    ws.quantity, ws.reserved, (ws.quantity - ws.reserved) AS available,
                    ws.minimum_stock,
                    to_char(ws.last_movement_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS last_movement_at
             FROM warehouse_stock ws
             LEFT JOIN warehouses w ON w.id = ws.warehouse_id
             WHERE ws.product_id = {product_id}
             ORDER BY ws.id"
        )
        .select_as()
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| StockRecord {
                warehouse_id: row.warehouse_id,
                warehouse_code: row.warehouse_code,
                warehouse_name: row.warehouse_name,
                warehouse_exists: row.warehouse_exists,
                quantity: row.quantity,
                reserved: row.reserved,
                available: row.available,
                minimum_stock: row.minimum_stock,
                last_movement_at: row.last_movement_at,
            })
            .collect())
    }

    async fn find_customer_price_type(
        &self,
        customer_id: Uuid,
    ) -> Result<Option<Uuid>, ProductError> {
        let row: Option<CustomerRow> = db::query!(
            "SELECT price_type_id FROM customers WHERE id = {customer_id}"
        )
        .select_one_as()
        .await?;
        match row {
            Some(row) => Ok(row.price_type_id),
            None => Err(ProductError::CustomerNotFound(format!(
                "Cliente no encontrado: {customer_id}"
            ))),
        }
    }

    async fn accessible_warehouse_ids(
        &self,
        customer_id: Uuid,
    ) -> Result<HashSet<Uuid>, ProductError> {
        let rows: Vec<IdRow> = db::query!(
            "SELECT warehouse_id AS id FROM customer_warehouse_access WHERE customer_id = {customer_id}"
        )
        .select_as()
        .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn available_product_ids(
        &self,
        warehouse_ids: &HashSet<Uuid>,
    ) -> Result<HashSet<Uuid>, ProductError> {
        if warehouse_ids.is_empty() {
            return Ok(HashSet::new());
        }
        let mut binds = Vec::new();
        let clause = in_clause(&mut binds, warehouse_ids);
        let sql = format!(
            "SELECT DISTINCT product_id AS id FROM warehouse_stock
             WHERE warehouse_id IN ({clause}) AND (quantity - reserved) > 0"
        );
        let connection = db::default_connection()?;
        let rows: Vec<IdRow> = apply_binds(connection.query(AssertSqlSafe(sql)), binds)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn category_name(&self, id: Uuid) -> Result<Option<String>, ProductError> {
        let name: Option<String> =
            db::query!("SELECT name FROM categories WHERE id = {id}")
                .scalar::<String>()
                .await?;
        Ok(name)
    }

    async fn require_category(&self, id: Uuid) -> Result<String, ProductError> {
        self.category_name(id)
            .await?
            .ok_or(ProductError::CategoryNotFound(id))
    }

    async fn price_type_name(&self, id: Uuid) -> Result<Option<String>, ProductError> {
        let name: Option<String> =
            db::query!("SELECT name FROM price_types WHERE id = {id}")
                .scalar::<String>()
                .await?;
        Ok(name)
    }

    async fn require_price_type(&self, id: Uuid) -> Result<(), ProductError> {
        let exists: Option<Uuid> =
            db::query!("SELECT id FROM price_types WHERE id = {id}")
                .scalar::<Uuid>()
                .await?;
        if exists.is_none() {
            return Err(ProductError::PriceTypeNotFound(id));
        }
        Ok(())
    }

    async fn existing_price_type_ids(&self, ids: &[Uuid]) -> Result<HashSet<Uuid>, ProductError> {
        if ids.is_empty() {
            return Ok(HashSet::new());
        }
        let mut binds = Vec::new();
        let clause = in_clause_slice(&mut binds, ids);
        let sql = format!("SELECT id FROM price_types WHERE id IN ({clause})");
        let connection = db::default_connection()?;
        let rows: Vec<IdRow> = apply_binds(connection.query(AssertSqlSafe(sql)), binds)
            .select_as()
            .await?;
        Ok(rows.into_iter().map(|row| row.id).collect())
    }

    async fn company_units_enabled(&self) -> Result<bool, ProductError> {
        let row: Option<SettingsRow> = db::query!(
            "SELECT units_enabled, sell_by_lot_enabled FROM company_settings
             WHERE company_id = '92000000-0000-0000-0000-000000000001'"
        )
        .select_one_as()
        .await?;
        let _ = COMPANY_ID;
        Ok(row.map(|row| row.units_enabled).unwrap_or(true))
    }

    async fn company_sell_by_lot_enabled(&self) -> Result<bool, ProductError> {
        let row: Option<SettingsRow> = db::query!(
            "SELECT units_enabled, sell_by_lot_enabled FROM company_settings
             WHERE company_id = '92000000-0000-0000-0000-000000000001'"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| row.sell_by_lot_enabled).unwrap_or(true))
    }

    async fn is_unit_enabled(&self, unit: &str) -> Result<bool, ProductError> {
        let rows: Vec<UnitSettingRow> = db::query!(
            "SELECT unit_code, enabled FROM company_unit_settings
             WHERE company_id = '92000000-0000-0000-0000-000000000001'"
        )
        .select_as()
        .await?;
        let normalized = unit.trim().to_uppercase();
        if rows.is_empty() {
            let defaults = ["UNIT", "KG", "G", "L", "ML", "M", "CM", "M2"];
            return Ok(defaults.contains(&normalized.as_str()));
        }
        Ok(rows
            .into_iter()
            .any(|row| row.enabled && row.unit_code.eq_ignore_ascii_case(&normalized)))
    }
}
