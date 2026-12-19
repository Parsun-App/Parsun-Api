use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::catalog::categories::application::exceptions::CategoryError;
use crate::features::catalog::categories::infrastructure::persistence::entities::CategoryEntity;

#[derive(Debug, db::FromRow)]
pub struct CategoryListRow {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub active: bool,
    pub deletable: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Default)]
pub struct CategoryQueries;

impl CategoryQueries {
    pub fn new() -> Self {
        Self
    }

    pub async fn exists_by_name(&self, name: &str) -> Result<bool, CategoryError> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM categories WHERE lower(name) = lower({name})")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn exists_by_name_and_id_not(&self, name: &str, exclude: Uuid) -> Result<bool, CategoryError> {
        let count: i64 =
            db::query!("SELECT COUNT(*) FROM categories WHERE lower(name) = lower({name}) AND id <> {exclude}")
                .scalar::<i64>()
                .await?
                .unwrap_or(0);
        Ok(count > 0)
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<CategoryEntity>, CategoryError> {
        let row: Option<CategoryEntity> = db::query!(
            "SELECT c.id, c.name, c.description, c.active,
                    to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM categories c WHERE c.id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row)
    }

    pub async fn insert(
        &self,
        category: &crate::features::catalog::categories::domain::entity::Category,
    ) -> Result<CategoryEntity, CategoryError> {
        let id = category.id();
        let name = category.name();
        let description = category.description();
        let row: Option<CategoryEntity> = db::query!(
            "INSERT INTO categories (id, name, description, active)
             VALUES ({id}, {name}, {description}, true)
             RETURNING id, name, description, active,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .insert_returning_as()
        .await?;
        row.ok_or_else(|| CategoryError::Infrastructure("Unable to create category".into()))
    }

    pub async fn update(
        &self,
        category: &crate::features::catalog::categories::domain::entity::Category,
    ) -> Result<CategoryEntity, CategoryError> {
        let id = category.id();
        let name = category.name();
        let description = category.description();
        let active = category.active();
        let row: Option<CategoryEntity> = db::query!(
            "UPDATE categories
             SET name = {name}, description = {description}, active = {active}, updated_at = CURRENT_TIMESTAMP
             WHERE id = {id}
             RETURNING id, name, description, active,
                       to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                       to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at"
        )
        .update_returning_as()
        .await?;
        row.ok_or(CategoryError::NotFound(id))
    }

    pub async fn count_active_products(&self, id: Uuid) -> Result<i64, CategoryError> {
        let count: i64 = db::query!("SELECT COUNT(*) FROM products WHERE category_id = {id} AND active")
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count)
    }

    pub async fn find_all_with_filters(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> Result<(Vec<CategoryListRow>, i64), CategoryError> {
        let search = search.map(str::to_owned);
        let search_order = if search.is_some() {
            "CASE WHEN c.name ILIKE $1 || '%' THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let mut where_sql = String::from(
            "WHERE ($1::text IS NULL OR c.name ILIKE '%' || $1 || '%') AND ($2::boolean IS NULL OR c.active = $2)",
        );
        if delete_only {
            where_sql.push_str(" AND NOT EXISTS (SELECT 1 FROM products p WHERE p.category_id = c.id AND p.active)");
        }
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM categories c {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(active)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows_sql = format!(
            "SELECT c.id, c.name, c.description, c.active,
                    (SELECT COUNT(*) FROM products p WHERE p.category_id = c.id AND p.active) = 0 AS deletable,
                    to_char(c.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(c.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM categories c {where_sql} ORDER BY {search_order}{order} LIMIT $3 OFFSET $4"
        );
        let rows: Vec<CategoryListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(active)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        Ok((rows, total))
    }
}
