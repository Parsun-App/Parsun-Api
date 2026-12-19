use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::finance::treasury::payment_methods::domain::entity::payment_method::PaymentMethod;
use crate::features::finance::treasury::payment_methods::domain::repository::payment_method_repository::PaymentMethodRepository;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

#[derive(Debug, db::FromRow)]
struct PaymentMethodRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    is_active: bool,
    created_at: String,
    updated_at: String,
}

impl PaymentMethodRow {
    fn into_domain(self) -> PaymentMethod {
        PaymentMethod::reconstitute(
            self.id,
            self.code,
            self.name,
            self.description,
            self.is_active,
            self.created_at,
            self.updated_at,
        )
    }
}

#[derive(Clone, Default)]
pub struct PaymentMethodRepositoryAdapter;

impl PaymentMethodRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

const TIMESTAMPS: &str = "to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at, to_char(updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at";

impl PaymentMethodRepository for PaymentMethodRepositoryAdapter {
    async fn save(&self, payment_method: &PaymentMethod) -> FinanceResult<PaymentMethod> {
        let id = payment_method.id.value();
        let code = payment_method.code.clone();
        let name = payment_method.name.clone();
        let description = payment_method.description.clone();
        let is_active = payment_method.is_active;
        let sql = format!(
            "INSERT INTO payment_methods (id, code, name, description, is_active, created_at, updated_at)
             VALUES ($1, $2, $3, $4, $5, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)
             ON CONFLICT (id) DO UPDATE SET code = EXCLUDED.code, name = EXCLUDED.name,
                description = EXCLUDED.description, is_active = EXCLUDED.is_active, updated_at = CURRENT_TIMESTAMP
             RETURNING id, code, name, description, is_active, {TIMESTAMPS}"
        );
        let row: Option<PaymentMethodRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(id)
            .bind(code)
            .bind(name)
            .bind(description)
            .bind(is_active)
            .insert_returning_as()
            .await?;
        row.map(PaymentMethodRow::into_domain)
            .ok_or_else(|| FinanceError::Infrastructure("Unable to save payment method".into()))
    }

    async fn find_by_id(&self, id: Uuid) -> FinanceResult<Option<PaymentMethod>> {
        let sql =
            format!("SELECT id, code, name, description, is_active, {TIMESTAMPS} FROM payment_methods WHERE id = $1");
        let row: Option<PaymentMethodRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(id)
            .select_one_as()
            .await?;
        Ok(row.map(PaymentMethodRow::into_domain))
    }

    async fn find_by_code(&self, code: &str) -> FinanceResult<Option<PaymentMethod>> {
        let code = code.to_owned();
        let sql =
            format!("SELECT id, code, name, description, is_active, {TIMESTAMPS} FROM payment_methods WHERE code = $1");
        let row: Option<PaymentMethodRow> = db::default_connection()?
            .query(AssertSqlSafe(sql))
            .bind(code)
            .select_one_as()
            .await?;
        Ok(row.map(PaymentMethodRow::into_domain))
    }

    async fn find_max_code_number(&self) -> FinanceResult<Option<i32>> {
        let value: Option<i32> = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT MAX(CAST(SUBSTRING(code, 4) AS integer)) FROM payment_methods WHERE code LIKE 'PM-%'"
                    .to_string(),
            ))
            .scalar::<i32>()
            .await?;
        Ok(value)
    }

    async fn delete(&self, id: Uuid) -> FinanceResult<()> {
        db::default_connection()?
            .query(AssertSqlSafe("DELETE FROM payment_methods WHERE id = $1".to_string()))
            .bind(id)
            .delete()
            .await?;
        Ok(())
    }

    async fn has_associated_records(&self, id: Uuid) -> FinanceResult<bool> {
        let count: i64 = db::default_connection()?
            .query(AssertSqlSafe(
                "SELECT COUNT(*) FROM payments WHERE payment_method_id = $1".to_string(),
            ))
            .bind(id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        Ok(count > 0)
    }

    async fn list(
        &self,
        search: Option<&str>,
        active: Option<bool>,
        delete_only: bool,
        page: i64,
        size: i64,
        order: &str,
    ) -> FinanceResult<(Vec<(PaymentMethod, bool)>, i64)> {
        let search = search.map(str::to_owned);
        let search_order = if search.is_some() {
            "CASE WHEN pm.name ILIKE $1 || '%' OR COALESCE(pm.description, '') ILIKE $1 || '%' THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let mut where_sql = String::from(
            "WHERE ($1::text IS NULL OR pm.name ILIKE '%' || $1 || '%' OR COALESCE(pm.description, '') ILIKE '%' || $1 || '%') AND ($2::boolean IS NULL OR pm.is_active = $2)",
        );
        if delete_only {
            where_sql.push_str(" AND NOT EXISTS (SELECT 1 FROM payments p WHERE p.payment_method_id = pm.id)");
        }
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM payment_methods pm {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(search.clone())
            .bind(active)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = page * size;
        let rows_sql = format!(
            "SELECT pm.id, pm.code, pm.name, pm.description, pm.is_active,
                    EXISTS (SELECT 1 FROM payments p WHERE p.payment_method_id = pm.id) AS has_associated_records,
                    to_char(pm.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(pm.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM payment_methods pm {where_sql} ORDER BY {search_order}{order} LIMIT $3 OFFSET $4"
        );
        #[derive(Debug, db::FromRow)]
        struct ListRow {
            id: Uuid,
            code: String,
            name: String,
            description: Option<String>,
            is_active: bool,
            has_associated_records: bool,
            created_at: String,
            updated_at: String,
        }
        let rows: Vec<ListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(search)
            .bind(active)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let result = rows
            .into_iter()
            .map(|row| {
                (
                    PaymentMethod::reconstitute(
                        row.id,
                        row.code,
                        row.name,
                        row.description,
                        row.is_active,
                        row.created_at,
                        row.updated_at,
                    ),
                    row.has_associated_records,
                )
            })
            .collect();
        Ok((result, total))
    }
}
