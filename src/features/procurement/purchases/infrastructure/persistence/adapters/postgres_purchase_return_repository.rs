use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase_return::PurchaseReturn;
use crate::features::procurement::purchases::domain::entity::purchase_return_line::PurchaseReturnLine;
use crate::features::procurement::purchases::domain::entity::purchase_return_line_allocation::PurchaseReturnLineAllocation;
use crate::features::procurement::purchases::domain::exceptions::purchase_return_not_found_exception::PurchaseReturnError;
use crate::features::procurement::purchases::domain::repository::purchase_return_repository::PurchaseReturnRepository;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_id::PurchaseReturnId;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_number::PurchaseReturnNumber;
use crate::features::procurement::purchases::domain::valueobjects::purchase_return_type::PurchaseReturnType;
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_return_entity::{
    PurchaseReturnListRow, PurchaseReturnRow,
};
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_return_line_entity::PurchaseReturnLineJoinRow;
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_return_number_sequence_entity::PurchaseReturnNumberSequenceRow;

#[derive(Clone, Default)]
pub struct PostgresPurchaseReturnRepository;

fn num(value: f64) -> String {
    format!("{value}")
}

impl PostgresPurchaseReturnRepository {
    pub fn new() -> Self {
        Self
    }

    fn to_domain(row: PurchaseReturnRow, lines: Vec<PurchaseReturnLine>) -> PurchaseReturn {
        PurchaseReturn::reconstitute(
            PurchaseReturnId::of(row.id),
            PurchaseReturnNumber::reconstitute(row.return_number),
            row.purchase_id,
            row.supplier_id,
            PurchaseReturnType::parse(&row.return_type).unwrap_or(PurchaseReturnType::Manual),
            row.reason,
            row.total,
            lines,
            row.created_by,
            row.created_by_name,
            row.created_at,
            row.updated_at,
            row.status,
            row.cancelled_reason,
            row.cancelled_at,
            row.cancelled_by,
        )
    }

    fn lines_from_join_rows(rows: Vec<PurchaseReturnLineJoinRow>) -> Vec<PurchaseReturnLine> {
        let mut line_ids: Vec<Uuid> = Vec::new();
        let mut lines: Vec<PurchaseReturnLine> = Vec::new();
        let mut allocations: Vec<Vec<PurchaseReturnLineAllocation>> = Vec::new();
        for row in rows {
            let position = match line_ids.iter().position(|id| *id == row.line_id) {
                Some(position) => position,
                None => {
                    line_ids.push(row.line_id);
                    lines.push(PurchaseReturnLine::reconstitute(
                        row.purchase_line_id,
                        row.product_id,
                        row.quantity,
                        row.unit_cost,
                        row.line_total,
                        Vec::new(),
                    ));
                    allocations.push(Vec::new());
                    line_ids.len() - 1
                }
            };
            if let (Some(allocation_id), Some(warehouse_id), Some(allocated)) =
                (row.allocation_id, row.warehouse_id, row.allocated)
            {
                allocations[position].push(PurchaseReturnLineAllocation::reconstitute(
                    allocation_id,
                    warehouse_id,
                    allocated,
                ));
            }
        }
        lines
            .into_iter()
            .enumerate()
            .map(|(position, line)| {
                let line_allocations = std::mem::take(&mut allocations[position]);
                PurchaseReturnLine::reconstitute(
                    line.purchase_line_id(),
                    line.product_id(),
                    line.quantity(),
                    line.unit_cost(),
                    line.subtotal(),
                    line_allocations,
                )
            })
            .collect()
    }
}

impl PurchaseReturnRepository for PostgresPurchaseReturnRepository {
    async fn save(&self, purchase_return: &PurchaseReturn) -> Result<PurchaseReturn, PurchaseReturnError> {
        let id = purchase_return.id().value();
        let return_number = purchase_return.return_number().value().to_owned();
        let purchase_id = purchase_return.purchase_id();
        let supplier_id = purchase_return.supplier_id();
        let return_type = purchase_return.return_type().as_str().to_owned();
        let reason = purchase_return.reason().to_owned();
        let total = num(purchase_return.total());
        let created_by = purchase_return.created_by();
        let created_by_name = purchase_return.created_by_name().to_owned();
        let connection = db::default_connection()?;
        let sql = r#"
            INSERT INTO purchase_returns (
                id, return_number, purchase_id, supplier_id, return_type, reason,
                total, created_by, created_by_name, created_at, updated_at, company_id
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7::text::numeric, $8, $9,
                CURRENT_TIMESTAMP, CURRENT_TIMESTAMP, '92000000-0000-0000-0000-000000000001'
            )
            ON CONFLICT (id) DO UPDATE SET
                reason = EXCLUDED.reason,
                total = EXCLUDED.total,
                updated_at = CURRENT_TIMESTAMP
        "#;
        connection
            .query(AssertSqlSafe(sql))
            .bind(id)
            .bind(return_number)
            .bind(purchase_id)
            .bind(supplier_id)
            .bind(return_type)
            .bind(reason)
            .bind(total)
            .bind(created_by)
            .bind(created_by_name)
            .insert()
            .await?;

        db::query!("DELETE FROM purchase_return_lines WHERE return_id = {id}")
            .delete()
            .await?;

        for line in purchase_return.lines() {
            let line_id = Uuid::new_v4();
            let purchase_line_id = line.purchase_line_id();
            let product_id = line.product_id();
            let quantity = num(line.quantity());
            let unit_cost = num(line.unit_cost());
            let line_total = num(line.subtotal());
            db::query!(
                "INSERT INTO purchase_return_lines
                 (id, return_id, purchase_line_id, product_id, quantity, unit_cost, line_total, company_id)
                 VALUES ({line_id}, {id}, {purchase_line_id}, {product_id},
                         {quantity}::text::numeric, {unit_cost}::text::numeric,
                         {line_total}::text::numeric, '92000000-0000-0000-0000-000000000001')"
            )
            .insert()
            .await?;
            for allocation in line.allocations() {
                let allocation_id = allocation.id();
                let warehouse_id = allocation.warehouse_id();
                let allocated = num(allocation.allocated());
                db::query!(
                    "INSERT INTO purchase_return_line_allocations
                     (id, purchase_return_line_id, warehouse_id, allocated, company_id)
                     VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocated}::text::numeric,
                             '92000000-0000-0000-0000-000000000001')"
                )
                .insert()
                .await?;
            }
        }

        self.find_by_id(PurchaseReturnId::of(id))
            .await?
            .ok_or_else(|| PurchaseReturnError::Infrastructure("Unable to load saved purchase return".into()))
    }

    async fn find_by_id(&self, id: PurchaseReturnId) -> Result<Option<PurchaseReturn>, PurchaseReturnError> {
        let return_id = id.value();
        let row: Option<PurchaseReturnRow> = db::query!(
            "SELECT r.id, r.return_number, r.purchase_id, r.supplier_id, r.return_type,
                    r.reason, r.total::double precision AS total, r.created_by,
                    r.created_by_name, r.status, r.cancelled_reason,
                    to_char(r.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                    r.cancelled_by,
                    to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(r.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM purchase_returns r WHERE r.id = {return_id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };
        let line_rows: Vec<PurchaseReturnLineJoinRow> = db::query!(
            "SELECT l.id AS line_id, l.purchase_line_id, l.product_id,
                    l.quantity::double precision AS quantity,
                    l.unit_cost::double precision AS unit_cost,
                    l.line_total::double precision AS line_total,
                    a.id AS allocation_id, a.warehouse_id,
                    a.allocated::double precision AS allocated
             FROM purchase_return_lines l
             LEFT JOIN purchase_return_line_allocations a ON a.purchase_return_line_id = l.id
             WHERE l.return_id = {return_id}
             ORDER BY l.id, a.id"
        )
        .select_as()
        .await?;
        let lines = Self::lines_from_join_rows(line_rows);
        Ok(Some(Self::to_domain(row, lines)))
    }

    async fn find_by_purchase_id(&self, purchase_id: Uuid) -> Result<Vec<PurchaseReturn>, PurchaseReturnError> {
        #[derive(Debug, db::FromRow)]
        struct IdRow {
            id: Uuid,
        }
        let rows: Vec<IdRow> =
            db::query!("SELECT id FROM purchase_returns WHERE purchase_id = {purchase_id} AND status <> 'CANCELLED' ORDER BY created_at DESC")
                .select_as()
                .await?;
        let mut result = Vec::with_capacity(rows.len());
        for row in rows {
            if let Some(purchase_return) = self.find_by_id(PurchaseReturnId::of(row.id)).await? {
                result.push(purchase_return);
            }
        }
        Ok(result)
    }

    #[allow(clippy::too_many_arguments)]
    async fn find_page_with_filters(
        &self,
        date_from: Option<&str>,
        date_to: Option<&str>,
        supplier_id: Option<Uuid>,
        purchase_id: Option<Uuid>,
        search: Option<&str>,
        return_type: Option<&str>,
        page: i64,
        size: i64,
        order_by: &str,
        order_dir: &str,
    ) -> Result<(Vec<(PurchaseReturn, i64)>, i64), PurchaseReturnError> {
        let where_clause = r#"WHERE ($1::text IS NULL OR r.created_at >= $1::text::timestamp)
            AND ($2::text IS NULL OR r.created_at <= $2::text::timestamp)
            AND ($3::uuid IS NULL OR r.supplier_id = $3::uuid)
            AND ($4::uuid IS NULL OR r.purchase_id = $4::uuid)
            AND ($5::text IS NULL OR r.return_type = $5::text)
            AND ($6::text IS NULL OR r.return_number ILIKE $6::text
                 OR r.reason ILIKE $6::text
                 OR EXISTS (
                     SELECT 1 FROM purchases p WHERE p.id = r.purchase_id
                     AND (p.purchase_number ILIKE $6::text OR p.supplier_name ILIKE $6::text)
                 ))"#;
        let search_pattern = search
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(|value| format!("%{}%", value.to_lowercase()));
        let return_type_value = return_type
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM purchase_returns r {where_clause}");
        let mut count_query = connection.query(AssertSqlSafe(count_sql));
        count_query = count_query
            .bind(date_from.map(str::to_owned))
            .bind(date_to.map(str::to_owned))
            .bind(supplier_id)
            .bind(purchase_id)
            .bind(return_type_value.clone())
            .bind(search_pattern.clone());
        let total: i64 = count_query.scalar::<i64>().await?.unwrap_or(0);

        let prop = match order_by {
            "returnNumber" => "r.return_number",
            "returnType" => "r.return_type",
            "total" => "r.total",
            _ => "r.created_at",
        };
        let direction = if order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let search_order = if search_pattern.is_some() {
            "CASE WHEN r.return_number ILIKE substring($6::text from 2) OR r.reason ILIKE substring($6::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let rows_sql = format!(
            "SELECT r.id, r.return_number, r.purchase_id, r.supplier_id, r.return_type,
                    r.reason, r.total::double precision AS total, r.created_by,
                    r.created_by_name,
                    to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(r.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at,
                    r.status,
                    (SELECT COUNT(*) FROM purchase_return_lines l WHERE l.return_id = r.id)::bigint AS line_count
             FROM purchase_returns r {where_clause}
             ORDER BY {search_order}{prop} {direction}, r.id {direction}
             LIMIT $7 OFFSET $8"
        );
        let mut rows_query = connection.query(AssertSqlSafe(rows_sql));
        rows_query = rows_query
            .bind(date_from.map(str::to_owned))
            .bind(date_to.map(str::to_owned))
            .bind(supplier_id)
            .bind(purchase_id)
            .bind(return_type_value)
            .bind(search_pattern)
            .bind(size)
            .bind(page * size);
        let rows: Vec<PurchaseReturnListRow> = rows_query.select_as().await?;
        let content = rows
            .into_iter()
            .map(|row| {
                let line_count = row.line_count;
                (Self::to_domain(row.into(), Vec::new()), line_count)
            })
            .collect();
        Ok((content, total))
    }

    async fn delete(&self, id: PurchaseReturnId) -> Result<(), PurchaseReturnError> {
        let return_id = id.value();
        db::query!("DELETE FROM purchase_returns WHERE id = {return_id}")
            .delete()
            .await?;
        Ok(())
    }

    async fn cancel(
        &self,
        id: PurchaseReturnId,
        reason: &str,
        cancelled_by: Uuid,
    ) -> Result<(), PurchaseReturnError> {
        let return_id = id.value();
        let reason = reason.to_owned();
        db::query!(
            "UPDATE purchase_returns SET status = 'CANCELLED', cancelled_reason = {reason},
                    cancelled_at = CURRENT_TIMESTAMP, cancelled_by = {cancelled_by},
                    updated_at = CURRENT_TIMESTAMP
             WHERE id = {return_id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn get_next_sequence_for_year(&self, year: i32) -> Result<i32, PurchaseReturnError> {
        let row: Option<PurchaseReturnNumberSequenceRow> = db::query!(
            "INSERT INTO purchase_return_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE
             SET next_value = purchase_return_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        row.map(|row| row.next_value)
            .ok_or_else(|| PurchaseReturnError::Infrastructure("Unable to fetch purchase return sequence".into()))
    }

    async fn count_by_purchase_return_number(&self, return_number: &str) -> Result<i64, PurchaseReturnError> {
        let count: Option<i64> =
            db::query!("SELECT COUNT(*) FROM purchase_returns WHERE return_number = {return_number}")
                .scalar::<i64>()
                .await?;
        Ok(count.unwrap_or(0))
    }
}
