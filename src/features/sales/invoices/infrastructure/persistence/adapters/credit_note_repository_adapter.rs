use laravel::db::{self, AssertSqlSafe};
use uuid::Uuid;

use crate::features::sales::invoices::domain::{
    entity::credit_note::{CreditNote, CreditNoteListFilters, CreditNoteProjection},
    exceptions::CreditNoteError,
    repository::credit_note_repository::CreditNoteRepository,
};

#[derive(Debug, db::FromRow)]
struct CreditNoteRow {
    id: Uuid,
    note_number: String,
    customer_id: Uuid,
    invoice_id: Uuid,
    amount: f64,
    reason: String,
    created_by: Uuid,
    created_by_name: String,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, db::FromRow)]
struct ListRow {
    id: Uuid,
    note_number: String,
    customer_id: Uuid,
    customer_name: Option<String>,
    customer_rif: Option<String>,
    invoice_id: Uuid,
    invoice_number: Option<String>,
    amount: f64,
    reason: String,
    created_by: Uuid,
    created_by_name: String,
    created_at: String,
    updated_at: String,
}

#[derive(Clone, Default)]
pub struct CreditNoteRepositoryAdapter;

impl CreditNoteRepositoryAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl CreditNoteRepository for CreditNoteRepositoryAdapter {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<CreditNote>, CreditNoteError> {
        let row: Option<CreditNoteRow> = db::query!(
            "SELECT cn.id, cn.note_number, cn.customer_id, cn.invoice_id,
                    cn.amount::float8 AS amount, cn.reason, cn.created_by, cn.created_by_name,
                    to_char(cn.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(cn.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM credit_notes cn WHERE cn.id = {id}"
        )
        .select_one_as()
        .await?;
        Ok(row.map(|row| {
            CreditNote::reconstitute(
                row.id,
                row.note_number,
                row.customer_id,
                row.invoice_id,
                row.amount,
                row.reason,
                row.created_by,
                row.created_by_name,
                row.created_at,
                row.updated_at,
            )
        }))
    }

    async fn save(&self, note: &CreditNote) -> Result<CreditNote, CreditNoteError> {
        let id = note.id();
        let note_number = note.note_number().to_owned();
        let customer_id = note.customer_id();
        let invoice_id = note.invoice_id();
        let amount = note.amount();
        let reason = note.reason().to_owned();
        let created_by = note.created_by();
        let created_by_name = note.created_by_name().to_owned();
        db::query!(
            "INSERT INTO credit_notes (id, note_number, customer_id, invoice_id, amount, reason,
                                       created_by, created_by_name, created_at, updated_at)
             VALUES ({id}, {note_number}, {customer_id}, {invoice_id}, {amount}::numeric, {reason},
                     {created_by}, {created_by_name}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
        )
        .insert()
        .await?;
        self.find_by_id(id)
            .await?
            .ok_or_else(|| CreditNoteError::Infrastructure("Unable to save credit note".into()))
    }

    async fn delete(&self, id: Uuid) -> Result<(), CreditNoteError> {
        db::query!("DELETE FROM credit_notes WHERE id = {id}").delete().await?;
        Ok(())
    }

    async fn next_sequence_for_year(&self, year: i32) -> Result<i32, CreditNoteError> {
        let next: Option<i32> = db::query!(
            "INSERT INTO credit_note_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE SET next_value = credit_note_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        Ok(next.unwrap_or(1))
    }

    async fn find_page(
        &self,
        filters: &CreditNoteListFilters,
    ) -> Result<(Vec<CreditNoteProjection>, i64), CreditNoteError> {
        let search_pattern = filters
            .search
            .as_ref()
            .map(|term| format!("%{}%", term.trim().to_lowercase()));
        let from_date = filters.date_from.clone();
        let to_date = filters.date_to.clone();
        let customer_id = filters.customer_id;
        let invoice_id = filters.invoice_id;
        let where_sql = "
            WHERE ($1::date IS NULL OR cn.created_at >= $1::date)
              AND ($2::date IS NULL OR cn.created_at < ($2::date + INTERVAL '1 day'))
              AND ($3::uuid IS NULL OR cn.customer_id = $3::uuid)
              AND ($4::text IS NULL OR cn.note_number ILIKE $4::text OR cn.reason ILIKE $4::text
                   OR EXISTS (SELECT 1 FROM invoices i WHERE i.id = cn.invoice_id
                              AND (i.invoice_number ILIKE $4::text
                                   OR i.customer_name ILIKE $4::text
                                   OR i.customer_rif ILIKE $4::text)))
              AND ($5::uuid IS NULL OR cn.invoice_id = $5::uuid)
        ";
        let direction = if filters.order_dir.eq_ignore_ascii_case("desc") {
            "DESC"
        } else {
            "ASC"
        };
        let column = match filters.order_by.as_str() {
            "noteNumber" | "creditNoteNumber" => "cn.note_number",
            "amount" => "cn.amount",
            _ => "cn.created_at",
        };
        let order_fragment = format!("{column} {direction}, cn.id {direction}");
        let search_order = if filters.search.is_some() {
            "CASE WHEN cn.note_number ILIKE substring($4::text from 2) OR cn.reason ILIKE substring($4::text from 2) THEN 0 ELSE 1 END, "
        } else {
            ""
        };
        let connection = db::default_connection()?;
        let count_sql = format!("SELECT COUNT(*) FROM credit_notes cn {where_sql}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(from_date.clone())
            .bind(to_date.clone())
            .bind(customer_id)
            .bind(search_pattern.clone())
            .bind(invoice_id)
            .scalar::<i64>()
            .await?
            .unwrap_or(0);
        let offset = filters.page * filters.size;
        let rows_sql = format!(
            "SELECT cn.id, cn.note_number, cn.customer_id, i.customer_name, i.customer_rif,
                    cn.invoice_id, i.invoice_number, cn.amount::float8 AS amount, cn.reason,
                    cn.created_by, cn.created_by_name,
                    to_char(cn.created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    to_char(cn.updated_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS updated_at
             FROM credit_notes cn
             LEFT JOIN invoices i ON i.id = cn.invoice_id
             {where_sql} ORDER BY {search_order}{order_fragment} LIMIT $6 OFFSET $7"
        );
        let rows: Vec<ListRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(from_date)
            .bind(to_date)
            .bind(customer_id)
            .bind(search_pattern)
            .bind(invoice_id)
            .bind(filters.size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows
            .into_iter()
            .map(|row| CreditNoteProjection {
                id: row.id,
                note_number: row.note_number,
                customer_id: row.customer_id,
                customer_name: row.customer_name,
                customer_rif: row.customer_rif,
                invoice_id: row.invoice_id,
                invoice_number: row.invoice_number,
                amount: row.amount,
                reason: row.reason,
                created_by: row.created_by,
                created_by_name: row.created_by_name,
                created_at: row.created_at,
                updated_at: row.updated_at,
            })
            .collect();
        Ok((content, total))
    }
}
