use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase::Purchase;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::features::procurement::purchases::infrastructure::persistence::adapters::postgres_purchase_return_repository::PostgresPurchaseReturnRepository;
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_entity::{
    PurchaseListRow, PurchaseRow,
};
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_line_entity::PurchaseLineJoinRow;
use crate::features::procurement::purchases::infrastructure::persistence::mappers::purchase_persistence_mapper::PurchasePersistenceMapper;

#[derive(Clone, Default)]
pub struct PostgresPurchaseRepository;

const PURCHASE_COLUMNS: &str = r#"
    p.id, p.purchase_number, p.supplier_id, p.supplier_name, p.supplier_rif,
    p.created_by, p.created_by_name, p.status, p.payment_type, p.notes,
    p.subtotal::double precision AS subtotal,
    p.returned_total::double precision AS returned_total,
    p.return_status,
    to_char(p.issue_date, 'YYYY-MM-DD') AS issue_date,
    to_char(p.due_date, 'YYYY-MM-DD') AS due_date,
    CASE WHEN p.confirmed_at IS NULL THEN NULL ELSE to_char(p.confirmed_at, 'YYYY-MM-DD"T"HH24:MI:SS') END AS confirmed_at,
    CASE WHEN p.cancelled_at IS NULL THEN NULL ELSE to_char(p.cancelled_at, 'YYYY-MM-DD"T"HH24:MI:SS') END AS cancelled_at,
    p.cancelled_reason,
    to_char(p.created_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS created_at,
    to_char(p.updated_at, 'YYYY-MM-DD"T"HH24:MI:SS') AS updated_at
"#;

const LINE_JOIN_SQL: &str = r#"
    SELECT l.id AS line_id, l.product_id, l.product_name, l.product_code,
           l.quantity::double precision AS quantity,
           l.unit_cost::double precision AS unit_cost,
           COALESCE(l.line_total, l.quantity * l.unit_cost)::double precision AS line_total,
           l.sell_by_lot, l.lot_type, l.units_per_lot,
           l.base_quantity::double precision AS base_quantity,
           a.id AS allocation_id, a.warehouse_id,
           a.quantity::double precision AS allocation_quantity
    FROM purchase_lines l
    LEFT JOIN purchase_line_allocations a ON a.purchase_line_id = l.id
    WHERE l.purchase_id = {purchase_id}
    ORDER BY l.id, a.id
"#;

impl PostgresPurchaseRepository {
    pub fn new() -> Self {
        Self
    }

    pub async fn find_by_id(&self, id: Uuid) -> Result<Option<Purchase>, PurchaseError> {
        let row: Option<PurchaseRow> = db::query!(
            "SELECT p.id, p.purchase_number, p.supplier_id, p.supplier_name, p.supplier_rif,
                    p.created_by, p.created_by_name, p.status, p.payment_type, p.notes,
                    p.subtotal::double precision AS subtotal,
                    p.returned_total::double precision AS returned_total,
                    p.return_status,
                    to_char(p.issue_date, 'YYYY-MM-DD') AS issue_date,
                    to_char(p.due_date, 'YYYY-MM-DD') AS due_date,
                    CASE WHEN p.confirmed_at IS NULL THEN NULL ELSE to_char(p.confirmed_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') END AS confirmed_at,
                    CASE WHEN p.cancelled_at IS NULL THEN NULL ELSE to_char(p.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') END AS cancelled_at,
                    p.cancelled_reason,
                    to_char(p.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(p.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM purchases p WHERE p.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let purchase_id = row.id;
        let line_rows: Vec<PurchaseLineJoinRow> = db::query!(
            "SELECT l.id AS line_id, l.product_id, l.product_name, l.product_code,
                    l.quantity::double precision AS quantity,
                    l.unit_cost::double precision AS unit_cost,
                    COALESCE(l.line_total, l.quantity * l.unit_cost)::double precision AS line_total,
                    l.sell_by_lot, l.lot_type, l.units_per_lot,
                    l.base_quantity::double precision AS base_quantity,
                    a.id AS allocation_id, a.warehouse_id,
                    a.quantity::double precision AS allocation_quantity
             FROM purchase_lines l
             LEFT JOIN purchase_line_allocations a ON a.purchase_line_id = l.id
             WHERE l.purchase_id = {purchase_id}
             ORDER BY l.id, a.id"
        )
        .select_as()
        .await?;
        let lines = PurchasePersistenceMapper::lines_from_join_rows(line_rows);
        let returns = PostgresPurchaseReturnRepository::new()
            .find_by_purchase_id(purchase_id)
            .await
            .map_err(|error| PurchaseError::Infrastructure(error.to_string()))?;
        Ok(Some(
            PurchasePersistenceMapper::to_domain(row, lines).with_returns(returns),
        ))
    }

    fn build_where(statuses: &[String]) -> (String, usize) {
        let count = statuses.len().max(1);
        let first: Vec<String> = (0..count).map(|i| format!("${}", 7 + i)).collect();
        let second: Vec<String> = (0..count).map(|i| format!("${}", 7 + count + i)).collect();
        let where_clause = format!(
            r#"WHERE ($1::text IS NULL OR p.created_at >= $1::text::timestamp)
               AND ($2::text IS NULL OR p.created_at <= $2::text::timestamp)
               AND ($3::uuid IS NULL OR p.supplier_id = $3::uuid)
               AND (p.status IN ({}) OR p.return_status IN ({}))
               AND ($4::uuid IS NULL OR EXISTS (
                   SELECT 1 FROM purchase_lines pl WHERE pl.purchase_id = p.id AND pl.product_id = $4::uuid
               ))
               AND ($5::uuid IS NULL OR EXISTS (
                   SELECT 1 FROM purchase_lines pl2
                   JOIN products pr ON pr.id = pl2.product_id
                   WHERE pl2.purchase_id = p.id AND pr.category_id = $5::uuid
               ))
               AND ($6::text IS NULL OR $6::text = '' OR p.purchase_number ILIKE $6::text
                    OR p.supplier_name ILIKE $6::text)"#,
            first.join(", "),
            second.join(", ")
        );
        (where_clause, 7 + count * 2)
    }

    fn order_fragment(order_by: &str, order_dir: &str) -> String {
        let prop = match order_by {
            "purchaseNumber" => "p.purchase_number",
            "supplierName" => "p.supplier_name",
            "status" => "p.status",
            "subtotal" => "p.subtotal",
            _ => "p.created_at",
        };
        let direction = if order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        format!("{prop} {direction}, p.id {direction}")
    }

    pub async fn find_page_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        statuses: &[String],
        search: Option<&str>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> Result<(Vec<(Purchase, i64)>, i64), PurchaseError> {
        let statuses = if statuses.is_empty() {
            vec![
                "DRAFT".to_owned(),
                "MANUFACTURING".to_owned(),
                "SENT".to_owned(),
                "RECEIVING".to_owned(),
                "CONFIRMED".to_owned(),
                "PAID".to_owned(),
                "PARTIALLY_PAID".to_owned(),
                "OVERDUE".to_owned(),
                "CANCELLED".to_owned(),
                "PARTIAL_RETURN".to_owned(),
                "FULLY_RETURNED".to_owned(),
            ]
        } else {
            statuses.to_vec()
        };
        let (where_clause, next_index) = Self::build_where(&statuses);
        let order = Self::order_fragment(order_by, order_dir);
        let search_order = if search.is_some_and(|value| !value.trim().is_empty()) {
            "CASE WHEN p.purchase_number ILIKE substring($6::text from 2) OR p.supplier_name ILIKE substring($6::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM purchases p {where_clause}");
        let mut count_query = connection.query(AssertSqlSafe(count_sql));
        count_query = count_query
            .bind(date_from.map(str::to_owned))
            .bind(date_to.map(str::to_owned))
            .bind(supplier_id)
            .bind(product_id)
            .bind(category_id)
            .bind(
                search
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(|v| format!("%{}%", v.to_lowercase())),
            );
        for status in &statuses {
            count_query = count_query.bind(status.clone());
        }
        for status in &statuses {
            count_query = count_query.bind(status.clone());
        }
        let total: i64 = count_query.scalar::<i64>().await?.unwrap_or(0);

        let rows_sql = format!(
            "SELECT {PURCHASE_COLUMNS},
                    (SELECT COUNT(*) FROM purchase_lines pl WHERE pl.purchase_id = p.id)::bigint AS line_count
             FROM purchases p {where_clause}
             ORDER BY {search_order}{order}
             LIMIT ${next_index} OFFSET ${}",
            next_index + 1
        );
        let mut rows_query = connection.query(AssertSqlSafe(rows_sql));
        rows_query = rows_query
            .bind(date_from.map(str::to_owned))
            .bind(date_to.map(str::to_owned))
            .bind(supplier_id)
            .bind(product_id)
            .bind(category_id)
            .bind(
                search
                    .map(str::trim)
                    .filter(|v| !v.is_empty())
                    .map(|v| format!("%{}%", v.to_lowercase())),
            );
        for status in &statuses {
            rows_query = rows_query.bind(status.clone());
        }
        for status in &statuses {
            rows_query = rows_query.bind(status.clone());
        }
        rows_query = rows_query.bind(size).bind(page * size);
        let rows: Vec<PurchaseListRow> = rows_query.select_as().await?;
        let result = rows
            .into_iter()
            .map(|row| {
                let line_count = row.line_count;
                (PurchasePersistenceMapper::to_domain(row.into(), Vec::new()), line_count)
            })
            .collect();
        Ok((result, total))
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn find_all_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        statuses: &[String],
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        order_by: &str,
        order_dir: &str,
    ) -> Result<Vec<(Purchase, i64)>, PurchaseError> {
        let statuses = if statuses.is_empty() {
            vec![
                "DRAFT".to_owned(),
                "MANUFACTURING".to_owned(),
                "SENT".to_owned(),
                "RECEIVING".to_owned(),
                "CONFIRMED".to_owned(),
                "PAID".to_owned(),
                "PARTIALLY_PAID".to_owned(),
                "OVERDUE".to_owned(),
                "CANCELLED".to_owned(),
                "PARTIAL_RETURN".to_owned(),
                "FULLY_RETURNED".to_owned(),
            ]
        } else {
            statuses.to_vec()
        };
        let (where_clause, _) = Self::build_where(&statuses);
        let order = Self::order_fragment(order_by, order_dir);
        let connection = db::default_connection()?;
        let rows_sql = format!(
            "SELECT {PURCHASE_COLUMNS},
                    (SELECT COUNT(*) FROM purchase_lines pl WHERE pl.purchase_id = p.id)::bigint AS line_count
             FROM purchases p {where_clause}
             ORDER BY {order}"
        );
        let mut query = connection.query(AssertSqlSafe(rows_sql));
        query = query
            .bind(date_from.map(str::to_owned))
            .bind(date_to.map(str::to_owned))
            .bind(supplier_id)
            .bind(product_id)
            .bind(category_id)
            .bind(Option::<String>::None);
        for status in &statuses {
            query = query.bind(status.clone());
        }
        for status in &statuses {
            query = query.bind(status.clone());
        }
        let rows: Vec<PurchaseListRow> = query.select_as().await?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let line_count = row.line_count;
                (PurchasePersistenceMapper::to_domain(row.into(), Vec::new()), line_count)
            })
            .collect())
    }

    pub async fn delete_by_id(&self, id: Uuid) -> Result<(), PurchaseError> {
        db::query!("DELETE FROM purchases WHERE id = {id}").delete().await?;
        Ok(())
    }

    pub async fn exists_by_supplier_id(&self, supplier_id: Uuid) -> Result<bool, PurchaseError> {
        let exists: Option<bool> = db::query!(
            "SELECT EXISTS(
                SELECT 1 FROM purchases WHERE supplier_id = {supplier_id}
                UNION ALL SELECT 1 FROM supplier_payments WHERE supplier_id = {supplier_id}
                UNION ALL SELECT 1 FROM supplier_balance_transactions WHERE supplier_id = {supplier_id}
                UNION ALL SELECT 1 FROM supplier_balances WHERE supplier_id = {supplier_id}
            )"
        )
        .scalar::<bool>()
        .await?;
        Ok(exists.unwrap_or(false))
    }

    pub async fn find_supplier_ids_with_purchases(&self, supplier_ids: &[Uuid]) -> Result<Vec<Uuid>, PurchaseError> {
        if supplier_ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders: Vec<String> = (0..supplier_ids.len()).map(|i| format!("${}", i + 1)).collect();
        let in_list = placeholders.join(", ");
        let sql = format!(
            "SELECT DISTINCT supplier_id FROM (
                SELECT supplier_id FROM purchases WHERE supplier_id IN ({in_list})
                UNION SELECT supplier_id FROM supplier_payments WHERE supplier_id IN ({in_list})
                UNION SELECT supplier_id FROM supplier_balance_transactions WHERE supplier_id IN ({in_list})
                UNION SELECT supplier_id FROM supplier_balances WHERE supplier_id IN ({in_list})
            ) x"
        );
        #[derive(Debug, db::FromRow)]
        struct SupplierIdRow {
            supplier_id: Uuid,
        }
        let connection = db::default_connection()?;
        let mut query = connection.query(AssertSqlSafe(sql));
        for id in supplier_ids {
            query = query.bind(*id);
        }
        let rows: Vec<SupplierIdRow> = query.select_as().await?;
        Ok(rows.into_iter().map(|row| row.supplier_id).collect())
    }
}
