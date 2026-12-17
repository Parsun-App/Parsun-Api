use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::invoices::application::dto::response::invoice_detail_response::{
    InvoiceDetailResponse, NoteInfo, ReturnDetail, ReturnLineAllocationDetail, ReturnLineDetail,
};
use crate::features::sales::invoices::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use crate::features::sales::invoices::invoices::domain::{
    exceptions::InvoiceError, repository::invoice_repository::InvoiceRepository,
};

#[derive(Debug, db::FromRow)]
struct NoteRow {
    id: Uuid,
    note_number: String,
    amount: f64,
    reason: String,
    created_at: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnRow {
    id: Uuid,
    return_number: String,
    return_type: String,
    reason: String,
    total: f64,
    created_at: String,
    created_by_name: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnLineRow {
    return_id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    quantity: f64,
    unit_price: f64,
    subtotal: f64,
}

#[derive(Debug, db::FromRow)]
struct ReturnAllocationRow {
    return_id: Uuid,
    product_id: Uuid,
    warehouse_id: Uuid,
    warehouse_name: String,
    allocated: f64,
}

pub struct GetInvoiceByIdUseCase<R: InvoiceRepository> {
    repository: R,
}

impl<R: InvoiceRepository> GetInvoiceByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<InvoiceDetailResponse, InvoiceError> {
        let invoice = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(InvoiceError::NotFound(id))?;

        let credit_rows: Vec<NoteRow> = db::query!(
            "SELECT id, note_number, amount::float8 AS amount, reason,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
             FROM credit_notes WHERE invoice_id = {id} ORDER BY created_at"
        )
        .select_as()
        .await?;
        let debit_rows: Vec<NoteRow> = db::query!(
            "SELECT id, note_number, amount::float8 AS amount, reason,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at
             FROM debit_notes WHERE invoice_id = {id} ORDER BY created_at"
        )
        .select_as()
        .await?;

        let credit_applied: f64 = credit_rows.iter().map(|row| row.amount).sum();
        let debit_applied: f64 = debit_rows.iter().map(|row| row.amount).sum();
        let mut notes: Vec<NoteInfo> = credit_rows
            .into_iter()
            .map(|row| NoteInfo {
                id: row.id,
                note_number: row.note_number,
                kind: "CREDIT".into(),
                amount: row.amount,
                reason: row.reason,
                application_date: row.created_at,
            })
            .collect();
        notes.extend(debit_rows.into_iter().map(|row| NoteInfo {
            id: row.id,
            note_number: row.note_number,
            kind: "DEBIT".into(),
            amount: row.amount,
            reason: row.reason,
            application_date: row.created_at,
        }));

        let returns = self.load_returns(id).await?;
        Ok(InvoiceMapper::to_detail_response(
            &invoice,
            credit_applied,
            debit_applied,
            notes,
            returns,
        ))
    }

    async fn load_returns(&self, invoice_id: Uuid) -> Result<Vec<ReturnDetail>, InvoiceError> {
        let return_rows: Vec<ReturnRow> = db::query!(
            "SELECT id, return_number, return_type, reason, total::float8 AS total,
                    to_char(created_at, 'YYYY-MM-DD\"T\"HH24:MI:SS') AS created_at,
                    created_by_name
             FROM returns WHERE invoice_id = {invoice_id} ORDER BY created_at DESC"
        )
        .select_as()
        .await?;
        let mut result = Vec::with_capacity(return_rows.len());
        for row in return_rows {
            let return_id = row.id;
            let line_rows: Vec<ReturnLineRow> = db::query!(
                "SELECT rl.return_id, rl.product_id, p.name AS product_name, p.code AS product_code,
                        rl.quantity::float8 AS quantity, rl.unit_price::float8 AS unit_price,
                        rl.line_total::float8 AS subtotal
                 FROM return_lines rl
                 JOIN products p ON p.id = rl.product_id
                 WHERE rl.return_id = {return_id}"
            )
            .select_as()
            .await?;
            let allocation_rows: Vec<ReturnAllocationRow> = db::query!(
                "SELECT rl.return_id, rl.product_id, a.warehouse_id,
                        COALESCE(w.name, '') AS warehouse_name, a.allocated::float8 AS allocated
                 FROM return_line_allocations a
                 JOIN return_lines rl ON rl.id = a.return_line_id
                 LEFT JOIN warehouses w ON w.id = a.warehouse_id
                 WHERE rl.return_id = {return_id}"
            )
            .select_as()
            .await?;
            let lines = line_rows
                .into_iter()
                .map(|line| {
                    let allocations = allocation_rows
                        .iter()
                        .filter(|alloc| alloc.product_id == line.product_id)
                        .map(|alloc| ReturnLineAllocationDetail {
                            warehouse_id: alloc.warehouse_id,
                            warehouse_name: alloc.warehouse_name.clone(),
                            allocated: alloc.allocated,
                        })
                        .collect();
                    ReturnLineDetail {
                        product_id: line.product_id,
                        product_name: line.product_name,
                        product_code: line.product_code,
                        quantity: line.quantity,
                        unit_price: line.unit_price,
                        subtotal: line.subtotal,
                        allocations,
                    }
                })
                .collect();
            result.push(ReturnDetail {
                id: row.id,
                return_number: row.return_number,
                return_type: row.return_type,
                reason: row.reason,
                total: row.total,
                created_at: row.created_at,
                created_by_name: row.created_by_name,
                lines,
            });
        }
        Ok(result)
    }
}
