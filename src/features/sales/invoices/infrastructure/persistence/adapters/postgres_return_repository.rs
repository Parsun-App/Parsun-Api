use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::sales::invoices::domain::{
    entity::{
        r#return::{Return, ReturnListFilters, ReturnListProjection},
        return_line::ReturnLine,
        return_line_allocation::ReturnLineAllocation,
    },
    exceptions::ReturnError,
    repository::return_repository::ReturnRepository,
};

#[derive(Debug, db::FromRow)]
struct ReturnRow {
    id: Uuid,
    return_number: String,
    invoice_id: Uuid,
    customer_id: Uuid,
    return_type: String,
    reason: String,
    total: f64,
    created_by: Uuid,
    created_by_name: String,
    status: String,
    cancelled_reason: Option<String>,
    cancelled_at: Option<String>,
    cancelled_by: Option<Uuid>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnLineRow {
    id: Uuid,
    invoice_line_id: Uuid,
    product_id: Uuid,
    quantity: f64,
    unit_price: f64,
    subtotal: f64,
}

#[derive(Debug, db::FromRow)]
struct ReturnAllocationRow {
    return_line_id: Uuid,
    id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    allocated: f64,
}

#[derive(Debug, db::FromRow)]
struct ListRow {
    id: Uuid,
    return_number: String,
    invoice_id: Uuid,
    invoice_number: String,
    customer_id: Uuid,
    customer_name: String,
    return_type: String,
    reason: String,
    total: f64,
    line_count: i64,
    status: String,
    created_at: String,
}

#[derive(Clone, Default)]
pub struct PostgresReturnRepository;

impl PostgresReturnRepository {
    pub fn new() -> Self {
        Self
    }
}

impl ReturnRepository for PostgresReturnRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<Return>, ReturnError> {
        let row: Option<ReturnRow> = db::query!(
            "SELECT r.id, r.return_number, r.invoice_id, r.customer_id, r.return_type,
                    r.reason, r.total::float8 AS total, r.created_by, r.created_by_name,
                    r.status, r.cancelled_reason,
                    to_char(r.cancelled_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS cancelled_at,
                    r.cancelled_by,
                    to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(r.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM returns r WHERE r.id = {id}"
        )
        .select_one_as()
        .await?;
        let Some(row) = row else {
            return Ok(None);
        };

        let line_rows: Vec<ReturnLineRow> = db::query!(
            "SELECT rl.id, rl.invoice_line_id, rl.product_id,
                    rl.quantity::float8 AS quantity, rl.unit_price::float8 AS unit_price,
                    rl.line_total::float8 AS subtotal
             FROM return_lines rl WHERE rl.return_id = {id} ORDER BY rl.id"
        )
        .select_as()
        .await?;
        let allocation_rows: Vec<ReturnAllocationRow> = db::query!(
            "SELECT a.return_line_id, a.id, a.warehouse_id,
                    COALESCE(w.name, '') AS warehouse_name, a.allocated::float8 AS allocated
             FROM return_line_allocations a
             JOIN return_lines rl ON rl.id = a.return_line_id
             LEFT JOIN warehouses w ON w.id = a.warehouse_id
             WHERE rl.return_id = {id}
             ORDER BY a.id"
        )
        .select_as()
        .await?;

        let lines = line_rows
            .into_iter()
            .map(|line| {
                let allocations = allocation_rows
                    .iter()
                    .filter(|allocation| allocation.return_line_id == line.id)
                    .map(|allocation| {
                        ReturnLineAllocation::reconstitute(
                            allocation.id,
                            allocation.warehouse_id,
                            allocation.warehouse_name.clone(),
                            allocation.allocated,
                        )
                    })
                    .collect();
                ReturnLine::create(
                    line.invoice_line_id,
                    line.product_id,
                    line.quantity,
                    line.unit_price,
                    line.subtotal,
                    allocations,
                )
            })
            .collect();

        Ok(Some(Return::reconstitute(
            row.id,
            row.return_number,
            row.invoice_id,
            row.customer_id,
            row.return_type,
            row.reason,
            row.total,
            row.created_by,
            row.created_by_name,
            lines,
            row.created_at,
            row.updated_at,
            row.status,
            row.cancelled_reason,
            row.cancelled_at,
            row.cancelled_by,
        )))
    }

    async fn save(&self, returned: &Return) -> Result<Return, ReturnError> {
        let id = returned.id();
        let return_number = returned.return_number().to_owned();
        let invoice_id = returned.invoice_id();
        let customer_id = returned.customer_id();
        let return_type = returned.return_type().to_owned();
        let reason = returned.reason().to_owned();
        let total = returned.total();
        let created_by = returned.created_by();
        let created_by_name = returned.created_by_name().to_owned();

        let exists: bool = db::query!("SELECT EXISTS(SELECT 1 FROM returns WHERE id = {id})")
            .scalar::<bool>()
            .await?
            .unwrap_or(false);
        if exists {
            db::query!(
                "UPDATE returns SET return_number = {return_number}, invoice_id = {invoice_id},
                        customer_id = {customer_id}, return_type = {return_type}, reason = {reason},
                        total = {total}::numeric, updated_at = CURRENT_TIMESTAMP
                 WHERE id = {id}"
            )
            .update()
            .await?;
        } else {
            db::query!(
                "INSERT INTO returns (id, return_number, invoice_id, customer_id, return_type,
                                      reason, total, created_by, created_by_name, created_at, updated_at)
                 VALUES ({id}, {return_number}, {invoice_id}, {customer_id}, {return_type},
                         {reason}, {total}::numeric, {created_by}, {created_by_name},
                         CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
            )
            .insert()
            .await?;
        }

        db::query!("DELETE FROM return_lines WHERE return_id = {id}")
            .delete()
            .await?;

        for line in returned.lines() {
            let line_id = Uuid::new_v4();
            let invoice_line_id = line.invoice_line_id();
            let product_id = line.product_id();
            let quantity = line.quantity();
            let unit_price = line.unit_price();
            let line_total = line.subtotal();
            db::query!(
                "INSERT INTO return_lines (id, return_id, invoice_line_id, product_id,
                                           quantity, unit_price, line_total)
                 VALUES ({line_id}, {id}, {invoice_line_id}, {product_id},
                         {quantity}::numeric, {unit_price}::numeric, {line_total}::numeric)"
            )
            .insert()
            .await?;
            for allocation in line.allocations() {
                let allocation_id = allocation.id();
                let warehouse_id = allocation.warehouse_id();
                let allocated = allocation.allocated();
                db::query!(
                    "INSERT INTO return_line_allocations (id, return_line_id, warehouse_id, allocated)
                     VALUES ({allocation_id}, {line_id}, {warehouse_id}, {allocated}::numeric)"
                )
                .insert()
                .await?;
            }
        }

        self.find_by_id(id)
            .await?
            .ok_or_else(|| ReturnError::Infrastructure("Unable to save return".into()))
    }

    async fn delete(&self, id: Uuid) -> Result<(), ReturnError> {
        db::query!(
            "DELETE FROM return_line_allocations
             WHERE return_line_id IN (SELECT id FROM return_lines WHERE return_id = {id})"
        )
        .delete()
        .await?;
        db::query!("DELETE FROM return_lines WHERE return_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM return_cancelled_allocations WHERE return_id = {id}")
            .delete()
            .await?;
        db::query!("DELETE FROM returns WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn cancel(&self, id: Uuid, reason: &str, cancelled_by: Uuid) -> Result<(), ReturnError> {
        let reason = reason.to_owned();
        db::query!(
            "UPDATE returns SET status = 'CANCELLED', cancelled_reason = {reason},
                    cancelled_at = CURRENT_TIMESTAMP, cancelled_by = {cancelled_by},
                    updated_at = CURRENT_TIMESTAMP
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    }

    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, ReturnError> {
        let next: Option<i32> = db::query!(
            "INSERT INTO return_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = return_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        Ok(next.unwrap_or(1))
    }

    async fn find_page(&self, filters: &ReturnListFilters) -> Result<(Vec<ReturnListProjection>, i64), ReturnError> {
        let search_pattern = filters
            .search
            .as_ref()
            .map(|term| format!("%{}%", term.trim().to_lowercase()));
        let from_date = filters.date_from.clone();
        let to_date = filters.date_to.clone();
        let customer_id = filters.customer_id;
        let invoice_id = filters.invoice_id;
        let return_type = filters.return_type.clone();
        let return_type_filter = return_type.clone().filter(|value| !value.trim().is_empty());

        let where_sql = "
            WHERE ($1::date IS NULL OR r.created_at >= $1::date)
              AND ($2::date IS NULL OR r.created_at < ($2::date + INTERVAL '1 day'))
              AND ($3::uuid IS NULL OR r.customer_id = $3::uuid)
              AND ($4::uuid IS NULL OR r.invoice_id = $4::uuid)
              AND ($5::text IS NULL OR UPPER(r.return_type) = UPPER($5::text))
              AND ($6::text IS NULL OR r.return_number ILIKE $6::text
                   OR r.reason ILIKE $6::text
                   OR EXISTS (SELECT 1 FROM invoices i WHERE i.id = r.invoice_id
                              AND (i.invoice_number ILIKE $6::text
                                   OR i.customer_name ILIKE $6::text
                                   OR i.customer_rif ILIKE $6::text)))
        ";
        let direction = if filters.order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let column = match filters.order_by.as_str() {
            "returnNumber" => "r.return_number",
            "returnType" => "r.return_type",
            "total" => "r.total",
            _ => "r.created_at",
        };
        let order_fragment = format!("{column} {direction}, r.id {direction}");
        let search_order = if filters.search.is_some() {
            "CASE WHEN r.return_number ILIKE substring($6::text from 2) OR r.reason ILIKE substring($6::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };

        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM returns r {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(from_date.clone())
            .bind(to_date.clone())
            .bind(customer_id)
            .bind(invoice_id)
            .bind(return_type_filter.clone())
            .bind(search_pattern.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        let offset = filters.page * filters.size;
        let rows_sql = format!(
            "SELECT r.id, r.return_number, r.invoice_id, COALESCE(i.invoice_number, '') AS invoice_number,
                    r.customer_id, COALESCE(i.customer_name, '') AS customer_name,
                    r.return_type, r.reason, r.total::float8 AS total,
                    COALESCE((SELECT COUNT(*) FROM return_lines rl WHERE rl.return_id = r.id), 0)::bigint AS line_count,
                    r.status,
                    to_char(r.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
             FROM returns r
             LEFT JOIN invoices i ON i.id = r.invoice_id
             {where_sql} ORDER BY {search_order}{order_fragment} LIMIT $7 OFFSET $8"
        );
        let rows: Vec<ListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(from_date)
            .bind(to_date)
            .bind(customer_id)
            .bind(invoice_id)
            .bind(return_type_filter)
            .bind(search_pattern)
            .bind(filters.size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| ReturnListProjection {
                id: row.id,
                return_number: row.return_number,
                invoice_id: row.invoice_id,
                invoice_number: row.invoice_number,
                customer_id: row.customer_id,
                customer_name: row.customer_name,
                return_type: row.return_type,
                reason: row.reason,
                total: row.total,
                line_count: row.line_count,
                status: row.status,
                created_at: row.created_at,
            })
            .collect();
        Ok((content, total))
    }
}
