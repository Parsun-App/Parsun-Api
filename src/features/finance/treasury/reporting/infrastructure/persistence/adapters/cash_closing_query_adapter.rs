use std::collections::{BTreeMap, HashMap};

use laravel::db;
use uuid::Uuid;

use crate::features::finance::treasury::reporting::application::dto::model::cash_closing_data::{
    CashClosingReportData, CashClosingRow, CashClosingSection, CashClosingSectionKind, CashClosingSummary,
    PaymentMethodColumn,
};
use crate::features::finance::treasury::shared::error::FinanceResult;
use crate::shared::infrastructure::report::messages;

pub struct CashClosingQueryAdapter;

#[derive(Debug, db::FromRow)]
struct InvoiceRow {
    id: Uuid,
    invoice_number: String,
    customer_name: String,
    payment_type: String,
    subtotal: f64,
    issue_date: String,
}

#[derive(Debug, db::FromRow)]
struct ReturnRow {
    return_number: String,
    total: f64,
    customer_name: String,
    created_date: String,
}

#[derive(Debug, db::FromRow)]
struct PaymentRow {
    id: Uuid,
    payment_number: String,
    amount: f64,
    balance_amount: f64,
    payment_method_id: Option<Uuid>,
    method_name: String,
    customer_name: String,
    payment_date: String,
}

#[derive(Debug, db::FromRow)]
struct AdvanceRow {
    amount: f64,
    number: String,
    customer_name: String,
    created_date: String,
    payment_method_id: Option<Uuid>,
    method_name: String,
    payment_id: Option<Uuid>,
}

#[derive(Debug, db::FromRow, Clone)]
struct SplitRow {
    payment_id: Uuid,
    payment_method_id: Option<Uuid>,
    source: String,
    amount: f64,
    method_name: String,
}

#[derive(Debug, db::FromRow)]
struct CreditNoteRow {
    note_number: String,
    invoice_id: Uuid,
    amount: f64,
    customer_name: String,
    invoice_issue_date: Option<String>,
    created_date: String,
}

#[derive(Debug, db::FromRow)]
struct CashMethodRow {
    id: Uuid,
    name: String,
}

impl CashClosingQueryAdapter {
    pub fn new() -> Self {
        Self
    }

    pub async fn load(&self, date: &str) -> FinanceResult<CashClosingReportData> {
        let invoices: Vec<InvoiceRow> = db::query!(
            "SELECT id, invoice_number, COALESCE(customer_name, '') AS customer_name,
                    COALESCE(payment_type, '') AS payment_type,
                    subtotal::float8 AS subtotal,
                    issue_date::text AS issue_date
             FROM invoices
             WHERE issue_date = {date}::date
               AND status NOT IN ('DRAFT', 'CANCELLED')
             ORDER BY invoice_number"
        )
        .select_as::<InvoiceRow>()
        .await?;

        let returns: Vec<ReturnRow> = db::query!(
            "SELECT r.return_number,
                    r.total::float8 AS total,
                    COALESCE(i.customer_name, '') AS customer_name,
                    to_char(r.created_at, 'YYYY-MM-DD') AS created_date
             FROM returns r
             LEFT JOIN invoices i ON i.id = r.invoice_id
             WHERE r.created_at >= {date}::date
               AND r.created_at < ({date}::date + INTERVAL '1 day')
             ORDER BY r.return_number"
        )
        .select_as::<ReturnRow>()
        .await?;

        let payments: Vec<PaymentRow> = db::query!(
            "SELECT p.id, p.payment_number,
                    p.amount::float8 AS amount,
                    p.balance_amount::float8 AS balance_amount,
                    p.payment_method_id,
                    COALESCE(pm.name, '') AS method_name,
                    COALESCE(c.legal_name, '') AS customer_name,
                    p.payment_date::text AS payment_date
             FROM payments p
             LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
             LEFT JOIN customers c ON c.id = p.customer_id
             WHERE p.payment_date = {date}::date
               AND p.status = 'APPLIED'
               AND NOT EXISTS (
                   SELECT 1 FROM balance_transactions bt
                   WHERE bt.type = 'ADVANCED'
                     AND bt.customer_id = p.customer_id
                     AND bt.number = p.payment_number
               )
             ORDER BY p.payment_number"
        )
        .select_as::<PaymentRow>()
        .await?;

        let advances: Vec<AdvanceRow> = db::query!(
            "SELECT bt.amount::float8 AS amount,
                    COALESCE(NULLIF(BTRIM(bt.number), ''), '-') AS number,
                    COALESCE(c.legal_name, '') AS customer_name,
                    to_char(bt.created_at, 'YYYY-MM-DD') AS created_date,
                    p.payment_method_id,
                    COALESCE(pm.name, '') AS method_name,
                    p.id AS payment_id
             FROM balance_transactions bt
             LEFT JOIN customers c ON c.id = bt.customer_id
             LEFT JOIN payments p ON p.payment_number = bt.number AND p.customer_id = bt.customer_id
             LEFT JOIN payment_methods pm ON pm.id = p.payment_method_id
             WHERE bt.type = 'ADVANCED'
               AND bt.amount > 0
               AND bt.created_at >= {date}::date
               AND bt.created_at < ({date}::date + INTERVAL '1 day')
             ORDER BY bt.created_at, bt.id"
        )
        .select_as()
        .await?;

        let splits: Vec<SplitRow> = db::query!(
            "SELECT ps.payment_id, ps.payment_method_id, ps.source,
                    ps.amount::float8 AS amount, COALESCE(pm.name, '') AS method_name
             FROM payment_splits ps
             JOIN payments p ON p.id = ps.payment_id
             LEFT JOIN payment_methods pm ON pm.id = ps.payment_method_id
             WHERE p.payment_date = {date}::date
               AND p.status = 'APPLIED'
             ORDER BY ps.position, ps.id"
        )
        .select_as()
        .await?;
        let mut splits_by_payment: HashMap<Uuid, Vec<SplitRow>> = HashMap::new();
        for split in &splits {
            splits_by_payment
                .entry(split.payment_id)
                .or_default()
                .push(split.clone());
        }

        let credit_notes: Vec<CreditNoteRow> = db::query!(
            "SELECT cn.note_number,
                    cn.invoice_id,
                    cn.amount::float8 AS amount,
                    COALESCE(i.customer_name, '') AS customer_name,
                    i.issue_date::text AS invoice_issue_date,
                    to_char(cn.created_at, 'YYYY-MM-DD') AS created_date
             FROM credit_notes cn
             LEFT JOIN invoices i ON i.id = cn.invoice_id
             WHERE cn.created_at >= {date}::date
               AND cn.created_at < ({date}::date + INTERVAL '1 day')
             ORDER BY cn.note_number"
        )
        .select_as::<CreditNoteRow>()
        .await?;

        let cash_method: Option<CashMethodRow> = db::query!(
            "SELECT id, name FROM payment_methods
             WHERE UPPER(code) = 'CASH'
             ORDER BY is_active DESC, name
             LIMIT 1"
        )
        .select_one_as::<CashMethodRow>()
        .await?;

        let columns = build_columns(&cash_method, &invoices, &payments, &advances, &splits);
        let method_index: HashMap<&str, usize> = columns
            .iter()
            .enumerate()
            .map(|(index, column)| (column.key.as_str(), index))
            .collect();
        let cash_key = resolve_cash_key(&cash_method, &invoices, &advances);
        let cash_index = cash_key.as_deref().and_then(|key| method_index.get(key).copied());

        let invoice_index: HashMap<Uuid, usize> = invoices
            .iter()
            .enumerate()
            .map(|(index, invoice)| (invoice.id, index))
            .collect();

        let mut notes_by_invoice: HashMap<Uuid, f64> = HashMap::new();
        for note in &credit_notes {
            let attributed =
                note.invoice_issue_date.as_deref() == Some(date) && invoice_index.contains_key(&note.invoice_id);
            if attributed {
                *notes_by_invoice.entry(note.invoice_id).or_insert(0.0) += note.amount;
            }
        }

        let mut sales_rows: Vec<CashClosingRow> = Vec::new();
        let sales_balance_total = 0.0f64;
        let mut sales_credit_note_total = 0.0f64;
        for invoice in &invoices {
            let mut method_amounts = vec![0.0; columns.len()];
            if invoice.payment_type.eq_ignore_ascii_case("CASH")
                && let Some(index) = cash_index
            {
                method_amounts[index] += invoice.subtotal;
            }
            let balance_applied = 0.0;
            let credit_note_applied = *notes_by_invoice.get(&invoice.id).unwrap_or(&0.0);
            sales_credit_note_total += credit_note_applied;
            sales_rows.push(CashClosingRow {
                date: invoice.issue_date.clone(),
                document_type: "FAC".to_owned(),
                document_number: invoice.invoice_number.clone(),
                total_operation: invoice.subtotal,
                method_amounts,
                balance_applied,
                credit_note_applied,
                customer_name: invoice.customer_name.clone(),
            });
        }
        for return_row in &returns {
            sales_rows.push(CashClosingRow {
                date: return_row.created_date.clone(),
                document_type: "DEV".to_owned(),
                document_number: return_row.return_number.clone(),
                total_operation: -return_row.total,
                method_amounts: vec![0.0; columns.len()],
                balance_applied: 0.0,
                credit_note_applied: 0.0,
                customer_name: return_row.customer_name.clone(),
            });
        }

        let mut receivable_rows: Vec<CashClosingRow> = Vec::new();
        let mut collections_balance_total = 0.0f64;
        let mut collections_credit_note_total = 0.0f64;
        for advance in &advances {
            let mut method_amounts = vec![0.0; columns.len()];
            let advance_splits = advance
                .payment_id
                .and_then(|id| splits_by_payment.get(&id))
                .filter(|items| !items.is_empty());
            if let Some(advance_splits) = advance_splits {
                for split in advance_splits {
                    if split.source == "CUSTOMER_BALANCE" {
                        continue;
                    }
                    let key = split
                        .payment_method_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "__OTHER__".to_owned());
                    if let Some(index) = method_index.get(key.as_str()) {
                        method_amounts[*index] += split.amount;
                    }
                }
            } else {
                let method_index_for_advance = advance
                    .payment_method_id
                    .and_then(|id| method_index.get(id.to_string().as_str()).copied())
                    .or(cash_index);
                if let Some(index) = method_index_for_advance {
                    method_amounts[index] += advance.amount;
                }
            }
            receivable_rows.push(CashClosingRow {
                date: advance.created_date.clone(),
                document_type: "ANT".to_owned(),
                document_number: advance.number.clone(),
                total_operation: advance.amount,
                method_amounts,
                balance_applied: 0.0,
                credit_note_applied: 0.0,
                customer_name: advance.customer_name.clone(),
            });
        }
        for payment in &payments {
            let payment_splits = splits_by_payment.get(&payment.id);
            let mut balance_part = 0.0f64;
            let mut method_amounts = vec![0.0; columns.len()];
            if let Some(payment_splits) = payment_splits.filter(|items| !items.is_empty()) {
                for split in payment_splits {
                    if split.source == "CUSTOMER_BALANCE" {
                        balance_part += split.amount;
                    } else {
                        let key = split
                            .payment_method_id
                            .map(|id| id.to_string())
                            .unwrap_or_else(|| "__OTHER__".to_owned());
                        if let Some(index) = method_index.get(key.as_str()) {
                            method_amounts[*index] += split.amount;
                        }
                    }
                }
            } else {
                balance_part = payment.balance_amount.clamp(0.0, payment.amount.max(0.0));
                let method_part = (payment.amount - balance_part).max(0.0);
                if method_part > 0.0 {
                    let key = payment
                        .payment_method_id
                        .map(|id| id.to_string())
                        .unwrap_or_else(|| "__OTHER__".to_owned());
                    if let Some(index) = method_index.get(key.as_str()) {
                        method_amounts[*index] += method_part;
                    }
                }
            }
            collections_balance_total += balance_part;
            receivable_rows.push(CashClosingRow {
                date: payment.payment_date.clone(),
                document_type: "PAG".to_owned(),
                document_number: payment.payment_number.clone(),
                total_operation: payment.amount,
                method_amounts,
                balance_applied: balance_part,
                credit_note_applied: 0.0,
                customer_name: payment.customer_name.clone(),
            });
        }
        for note in &credit_notes {
            let attributed =
                note.invoice_issue_date.as_deref() == Some(date) && invoice_index.contains_key(&note.invoice_id);
            if attributed {
                continue;
            }
            collections_credit_note_total += note.amount;
            receivable_rows.push(CashClosingRow {
                date: note.created_date.clone(),
                document_type: "NC".to_owned(),
                document_number: note.note_number.clone(),
                total_operation: note.amount,
                method_amounts: vec![0.0; columns.len()],
                balance_applied: 0.0,
                credit_note_applied: note.amount,
                customer_name: note.customer_name.clone(),
            });
        }
        receivable_rows.sort_by(|left, right| {
            document_order(&left.document_type)
                .cmp(&document_order(&right.document_type))
                .then_with(|| left.document_number.cmp(&right.document_number))
        });

        let sales_method_totals = sum_method_amounts(&sales_rows, columns.len());
        let receivable_method_totals = sum_method_amounts(&receivable_rows, columns.len());
        let sales_total_operation: f64 = sales_rows.iter().map(|row| row.total_operation).sum();
        let receivables_total_operation: f64 = receivable_rows.iter().map(|row| row.total_operation).sum();

        let total_invoices: f64 = invoices.iter().map(|invoice| invoice.subtotal).sum();
        let total_returns: f64 = returns.iter().map(|return_row| return_row.total).sum();
        let total_sales = total_invoices - total_returns;
        let sales_methods_sum: f64 = sales_method_totals.iter().sum();
        let collections_methods_sum: f64 = receivable_method_totals.iter().sum();
        let total_income_sales = sales_methods_sum + sales_balance_total + sales_credit_note_total;
        let total_income_collections =
            collections_methods_sum + collections_balance_total + collections_credit_note_total;
        let total_income = total_income_sales + total_income_collections;
        let total_balance_applied = sales_balance_total + collections_balance_total;
        let total_credit_notes = sales_credit_note_total + collections_credit_note_total;
        let total_third_party = total_balance_applied + total_credit_notes;
        let method_totals: Vec<f64> = (0..columns.len())
            .map(|index| sales_method_totals[index] + receivable_method_totals[index])
            .collect();
        let total_in_dollars: f64 = method_totals.iter().sum();

        let summary = CashClosingSummary {
            total_invoices,
            total_returns,
            total_sales,
            total_income_sales,
            total_income_collections,
            total_income,
            total_balance_applied_sales: sales_balance_total,
            total_balance_applied_collections: collections_balance_total,
            total_balance_applied,
            total_credit_notes,
            total_third_party,
            total_income_net_third_party: total_income - total_third_party,
            total_in_dollars,
            total_credit_balance: total_sales - total_income_sales,
            invoice_count: invoices.len() as i64,
            return_count: returns.len() as i64,
            payment_count: receivable_rows.iter().filter(|row| row.document_type == "PAG").count() as i64,
            advance_count: advances.len() as i64,
            credit_note_count: credit_notes.len() as i64,
            method_totals,
        };

        Ok(CashClosingReportData {
            date: date.to_owned(),
            columns,
            sales: CashClosingSection {
                kind: CashClosingSectionKind::Sales,
                rows: sales_rows,
                total_operation: sales_total_operation,
                method_totals: sales_method_totals,
                total_balance_applied: sales_balance_total,
                total_credit_note_applied: sales_credit_note_total,
            },
            receivables: CashClosingSection {
                kind: CashClosingSectionKind::Receivables,
                rows: receivable_rows,
                total_operation: receivables_total_operation,
                method_totals: receivable_method_totals,
                total_balance_applied: collections_balance_total,
                total_credit_note_applied: collections_credit_note_total,
            },
            grand_total: sales_total_operation + receivables_total_operation,
            summary,
        })
    }
}

fn document_order(document_type: &str) -> u8 {
    match document_type {
        "ANT" => 0,
        "PAG" => 1,
        "NC" => 2,
        _ => 3,
    }
}

fn sum_method_amounts(rows: &[CashClosingRow], column_count: usize) -> Vec<f64> {
    let mut totals = vec![0.0; column_count];
    for row in rows {
        for (index, amount) in row.method_amounts.iter().enumerate() {
            if index < column_count {
                totals[index] += amount;
            }
        }
    }
    totals
}

fn resolve_cash_key(
    cash_method: &Option<CashMethodRow>,
    invoices: &[InvoiceRow],
    advances: &[AdvanceRow],
) -> Option<String> {
    let cash_needed = invoices
        .iter()
        .any(|invoice| invoice.payment_type.eq_ignore_ascii_case("CASH"))
        || !advances.is_empty();
    if !cash_needed {
        return None;
    }
    match cash_method {
        Some(method) => Some(method.id.to_string()),
        None => Some("__CASH__".to_owned()),
    }
}

fn build_columns(
    cash_method: &Option<CashMethodRow>,
    invoices: &[InvoiceRow],
    payments: &[PaymentRow],
    advances: &[AdvanceRow],
    splits: &[SplitRow],
) -> Vec<PaymentMethodColumn> {
    let mut labels: BTreeMap<String, String> = BTreeMap::new();
    for split in splits {
        if split.source != "CUSTOMER_BALANCE" && split.amount > 0.0 {
            let key = split
                .payment_method_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "__OTHER__".to_owned());
            let label = split.method_name.trim();
            let label = if label.is_empty() { "-" } else { label };
            labels.entry(key).or_insert_with(|| label.to_owned());
        }
    }
    for advance in advances {
        if advance.amount > 0.0
            && let Some(id) = advance.payment_method_id
        {
            let label = advance.method_name.trim();
            let label = if label.is_empty() { "-" } else { label };
            labels.entry(id.to_string()).or_insert_with(|| label.to_owned());
        }
    }
    for payment in payments {
        let method_part = (payment.amount - payment.balance_amount).max(0.0);
        if method_part > 0.0 {
            let key = payment
                .payment_method_id
                .map(|id| id.to_string())
                .unwrap_or_else(|| "__OTHER__".to_owned());
            let label = payment.method_name.trim();
            let label = if label.is_empty() { "-" } else { label };
            labels.entry(key).or_insert_with(|| label.to_owned());
        }
    }
    let cash_key = resolve_cash_key(cash_method, invoices, advances);
    if let Some(key) = &cash_key {
        let label = match cash_method {
            Some(method) => method.name.clone(),
            None => messages::text("finance.treasury.cash_closing.reports.cash").to_owned(),
        };
        labels.entry(key.clone()).or_insert(label);
    }
    let mut columns: Vec<PaymentMethodColumn> = Vec::new();
    if let Some(key) = &cash_key
        && let Some(label) = labels.get(key)
    {
        columns.push(PaymentMethodColumn {
            key: key.clone(),
            label: label.clone(),
        });
    }
    let mut others: Vec<PaymentMethodColumn> = labels
        .into_iter()
        .filter(|(key, _)| cash_key.as_deref() != Some(key.as_str()))
        .map(|(key, label)| PaymentMethodColumn { key, label })
        .collect();
    others.sort_by(|left, right| {
        left.label
            .to_lowercase()
            .cmp(&right.label.to_lowercase())
            .then_with(|| left.key.cmp(&right.key))
    });
    columns.extend(others);
    columns
}
