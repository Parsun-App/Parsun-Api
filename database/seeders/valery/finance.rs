use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::db::seeder;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use uuid::Uuid;

use super::csv::{admin_user_id, decimal, load, money, or_default, seed_id, text, timestamp, trim};

const TS_PAYMENT_METHODS: &str = "2026-01-01T11:00:00Z";
const TS_PLACEHOLDER: &str = "2026-01-01T00:00:00Z";

#[derive(Clone)]
struct PaymentMethodRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    is_active: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct PlaceholderProductRow {
    id: Uuid,
    code: String,
    name: String,
    description: Option<String>,
    category_id: Uuid,
    composite: bool,
    base_unit: String,
    active: bool,
    purchase_price: Option<Decimal>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone)]
struct InvoiceRow {
    id: Uuid,
    invoice_number: String,
    customer_id: Uuid,
    customer_name: String,
    customer_rif: String,
    created_by: Uuid,
    created_by_name: String,
    status: String,
    payment_type: String,
    notes: String,
    subtotal: Decimal,
    returned_total: Decimal,
    created_at: Timestamp,
    updated_at: Timestamp,
    issue_date: Date,
    due_date: Date,
}

#[derive(Clone)]
struct InvoiceLineRow {
    id: Uuid,
    invoice_id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    quantity: Decimal,
    returned_quantity: Decimal,
    unit_price: Decimal,
    line_total: Decimal,
    sell_by_lot: bool,
    base_quantity: Decimal,
}

#[derive(Clone)]
struct BalanceTxRow {
    id: Uuid,
    customer_id: Uuid,
    kind: String,
    amount: Decimal,
    reference_type: String,
    number: Option<String>,
    reference_number: Option<String>,
    created_by: Uuid,
    created_at: Timestamp,
}

#[derive(Clone)]
struct BalanceUpsertRow {
    id: Uuid,
    customer_id: Uuid,
    total_balance: Decimal,
    created_at: Timestamp,
    updated_at: Timestamp,
}

fn zero() -> Decimal {
    "0".parse().unwrap()
}

fn java_hash(value: &str) -> i64 {
    let mut hash: i32 = 0;
    for unit in value.encode_utf16() {
        hash = hash.wrapping_mul(31).wrapping_add(unit as i32);
    }
    (hash as i64).abs()
}

fn normalize_product_code(code: &str, name: &str) -> String {
    let normalized = code.trim();
    if normalized.is_empty() {
        format!("SIN-CODIGO-{}", java_hash(name))
    } else {
        normalized.to_owned()
    }
}

#[seeder]
pub async fn valery_payment_methods() -> laravel::Result<()> {
    let created = timestamp(TS_PAYMENT_METHODS);
    let methods = [
        ("cash", "CASH", "Efectivo", "Pago en efectivo (Valery)"),
        (
            "transfer",
            "TRANSFER",
            "Transferencia",
            "Transferencia bancaria (Valery)",
        ),
        (
            "card",
            "CARD",
            "Tarjeta credito/debito",
            "Tarjeta de credito o debito (Valery)",
        ),
        ("mobile", "MOBILE_PAYMENT", "Pago movil", "Pago movil bancario (Valery)"),
        ("check", "CHECK", "Cheque", "Cheque bancario (Valery)"),
        (
            "deposit",
            "BANK_DEPOSIT",
            "Deposito bancario",
            "Deposito bancario (Valery)",
        ),
        ("foreign", "FOREIGN_CURRENCY", "Divisas", "Pago en divisas (Valery)"),
        ("ticket", "FOOD_TICKET", "Cesta ticket", "Cesta ticket (Valery)"),
        ("coupons", "COUPONS", "Cupones", "Cupones de descuento (Valery)"),
    ];
    let rows: Vec<PaymentMethodRow> = methods
        .iter()
        .map(|(key, code, name, description)| PaymentMethodRow {
            id: seed_id(&format!("valery.payment-method.{key}")),
            code: (*code).to_owned(),
            name: (*name).to_owned(),
            description: Some((*description).to_owned()),
            is_active: true,
            created_at: created.clone(),
            updated_at: created.clone(),
        })
        .collect();
    db::query!(
        "INSERT INTO payment_methods (id, code, name, description, is_active, created_at, updated_at)
         VALUES {...rows(id, code, name, description, is_active, created_at, updated_at)}
         ON CONFLICT DO NOTHING"
    )
    .insert()
    .await?;
    Ok(())
}

fn sorted_invoice_rows() -> Vec<super::csv::Row> {
    let mut rows = load(include_bytes!("invoices.csv.gz"));
    rows.sort_by(|left, right| {
        text(left, 4)
            .cmp(text(right, 4))
            .then_with(|| text(left, 0).cmp(text(right, 0)))
            .then_with(|| text(left, 12).cmp(text(right, 12)))
    });
    rows
}

fn assigned_invoice_numbers(
    rows: &[super::csv::Row],
    customer_codes: &HashSet<String>,
) -> (HashMap<String, String>, HashMap<String, String>, HashMap<i32, i32>) {
    let mut by_key = HashMap::new();
    let mut by_document = HashMap::new();
    let mut next_by_year: HashMap<i32, i32> = HashMap::new();
    for row in rows {
        let customer_code = text(row, 1);
        if !customer_codes.contains(customer_code) && !customer_codes.contains("00") {
            continue;
        }
        let issue_raw = text(row, 4);
        let issue_text = if issue_raw.len() >= 10 {
            &issue_raw[..10]
        } else {
            "2026-01-01"
        };
        let year: i32 = issue_text[..4].parse().unwrap_or(2026);
        let next = next_by_year.entry(year).or_insert(0);
        *next += 1;
        let number = format!("INV-{year}-{:05}", *next);
        by_key.insert(text(row, 12).to_owned(), number.clone());
        let document = text(row, 0).trim();
        if !document.is_empty() {
            by_document.insert(document.to_owned(), number);
        }
    }
    (by_key, by_document, next_by_year)
}

#[seeder]
pub async fn valery_invoices() -> laravel::Result<()> {
    let admin = admin_user_id();
    let placeholder_ts = timestamp(TS_PLACEHOLDER);
    let generic_category = seed_id("valery.category.00");

    let product_codes: HashSet<String> = load(include_bytes!("products.csv.gz"))
        .iter()
        .map(|row| trim(text(row, 0), 50))
        .filter(|code| !code.is_empty())
        .collect();
    let customer_codes: HashSet<String> = load(include_bytes!("customers.csv.gz"))
        .iter()
        .map(|row| text(row, 0).to_owned())
        .filter(|code| !code.is_empty())
        .collect();

    let raw_lines = load(include_bytes!("invoice_lines_only.csv.gz"));
    let mut lines_by_key: HashMap<String, Vec<super::csv::Row>> = HashMap::new();
    for row in raw_lines {
        let key = text(&row, 0).to_owned();
        lines_by_key.entry(key).or_default().push(row);
    }

    let mut placeholder_codes: HashSet<String> = HashSet::new();
    for rows in lines_by_key.values() {
        for row in rows {
            let normalized = normalize_product_code(text(row, 2), text(row, 3));
            if !product_codes.contains(&normalized) {
                placeholder_codes.insert(normalized);
            }
        }
    }
    let placeholders: Vec<PlaceholderProductRow> = placeholder_codes
        .iter()
        .map(|code| {
            let original = lines_by_key
                .values()
                .flat_map(|rows| rows.iter())
                .find(|row| normalize_product_code(text(row, 2), text(row, 3)) == *code)
                .map(|row| text(row, 3).to_owned())
                .unwrap_or_default();
            PlaceholderProductRow {
                id: seed_id(&format!("valery.product.{code}")),
                code: trim(code, 50),
                name: trim(&or_default(&original, code), 200),
                description: Some("Producto referenciado por documentos Valery".into()),
                category_id: generic_category,
                composite: false,
                base_unit: "UNIT".into(),
                active: false,
                purchase_price: Some(zero()),
                created_at: placeholder_ts.clone(),
                updated_at: placeholder_ts.clone(),
            }
        })
        .collect();
    for chunk in placeholders.chunks(500) {
        db::query!(
            "INSERT INTO products (id, code, name, description, category_id, composite, base_unit, active, purchase_price, created_at, updated_at)
             VALUES {...chunk(id, code, name, description, category_id, composite, base_unit, active, purchase_price, created_at, updated_at)}
             ON CONFLICT DO NOTHING"
        ).insert().await?;
    }

    let invoice_rows = sorted_invoice_rows();
    let (number_by_key, _, next_by_year) = assigned_invoice_numbers(&invoice_rows, &customer_codes);
    let mut invoices = Vec::new();
    let mut lines: Vec<InvoiceLineRow> = Vec::new();
    for row in &invoice_rows {
        let key = text(row, 12);
        let raw_document = text(row, 0);
        let document = if raw_document.is_empty() {
            format!("S/N-{key}")
        } else {
            raw_document.to_owned()
        };
        let customer_code = text(row, 1);
        let customer_id = if customer_codes.contains(customer_code) {
            seed_id(&format!("valery.customer.{customer_code}"))
        } else if customer_codes.contains("00") {
            seed_id("valery.customer.00")
        } else {
            continue;
        };
        let id = seed_id(&format!("valery.invoice.{document}#{key}"));
        let invoice_number = number_by_key
            .get(key)
            .cloned()
            .unwrap_or_else(|| trim(&format!("INV-2026-{:05}", 1), 50));
        let issue_raw = text(row, 4);
        let issue_text = if issue_raw.len() >= 10 {
            &issue_raw[..10]
        } else {
            "2026-01-01"
        };
        let issue_date: Date = issue_text.parse().unwrap_or_else(|_| "2026-01-01".parse().unwrap());
        let due_date: Date = {
            let due_raw = text(row, 5);
            if due_raw.len() >= 10 {
                due_raw[..10].parse().unwrap_or_else(|_| issue_date)
            } else {
                issue_date
            }
        };
        let created = timestamp(&format!("{issue_text}T08:00:00Z"));
        let credit = money(row, 9) > zero();
        invoices.push(InvoiceRow {
            id,
            invoice_number,
            customer_id,
            customer_name: trim(text(row, 2), 200),
            customer_rif: trim(text(row, 3), 50),
            created_by: admin,
            created_by_name: "Parsun Administrator".into(),
            status: if credit { "PENDING_PAYMENT" } else { "PAID" }.into(),
            payment_type: if credit { "CREDIT" } else { "CASH" }.into(),
            notes: "Importado de Valery".into(),
            subtotal: money(row, 6),
            returned_total: zero(),
            created_at: created.clone(),
            updated_at: created.clone(),
            issue_date,
            due_date,
        });
        if let Some(invoice_lines) = lines_by_key.get(key) {
            for (index, line) in invoice_lines.iter().enumerate() {
                let product_name = text(line, 3);
                let product_code = text(line, 2);
                let normalized = normalize_product_code(product_code, product_name);
                let quantity = decimal(line, 4);
                lines.push(InvoiceLineRow {
                    id: seed_id(&format!("valery.invoice-line.{document}.{}", index + 1)),
                    invoice_id: id,
                    product_id: seed_id(&format!("valery.product.{normalized}")),
                    product_name: trim(product_name, 200),
                    product_code: trim(product_code, 50),
                    quantity: quantity.clone(),
                    returned_quantity: zero(),
                    unit_price: money(line, 5),
                    line_total: money(line, 6),
                    sell_by_lot: false,
                    base_quantity: quantity,
                });
            }
        }
    }
    for chunk in invoices.chunks(500) {
        db::query!(
            "INSERT INTO invoices (id, invoice_number, customer_id, customer_name, customer_rif, created_by, created_by_name, status, payment_type, notes, subtotal, returned_total, created_at, updated_at, issue_date, due_date)
             VALUES {...chunk(id, invoice_number, customer_id, customer_name, customer_rif, created_by, created_by_name, status, payment_type, notes, subtotal, returned_total, created_at, updated_at, issue_date, due_date)}
             ON CONFLICT DO NOTHING"
        ).insert().await?;
    }
    for chunk in lines.chunks(500) {
        db::query!(
            "INSERT INTO invoice_lines (id, invoice_id, product_id, product_name, product_code, quantity, returned_quantity, unit_price, line_total, sell_by_lot, base_quantity)
             VALUES {...chunk(id, invoice_id, product_id, product_name, product_code, quantity, returned_quantity, unit_price, line_total, sell_by_lot, base_quantity)}
             ON CONFLICT DO NOTHING"
        ).insert().await?;
    }
    for (year, count) in next_by_year {
        let next_value = count + 1;
        db::query!(
            "INSERT INTO invoice_number_sequence (year, next_value) VALUES ({year}, {next_value})
             ON CONFLICT (year) DO UPDATE SET next_value = EXCLUDED.next_value"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[seeder]
pub async fn valery_receivables() -> laravel::Result<()> {
    let admin = admin_user_id();
    let customer_codes: HashSet<String> = load(include_bytes!("customers.csv.gz"))
        .iter()
        .map(|row| text(row, 0).to_owned())
        .filter(|code| !code.is_empty())
        .collect();
    let invoice_rows = sorted_invoice_rows();
    let (_, number_by_document, _) = assigned_invoice_numbers(&invoice_rows, &customer_codes);
    let rows = load(include_bytes!("receivables.csv.gz"));
    let mut transactions = Vec::new();
    let mut totals: HashMap<Uuid, (String, Decimal, Timestamp)> = HashMap::new();
    for row in &rows {
        let document = text(row, 0);
        let balance = money(row, 9);
        if document.is_empty() || balance <= zero() {
            continue;
        }
        let code = text(row, 2);
        let (customer_id, balance_code) = if customer_codes.contains(code) {
            (seed_id(&format!("valery.customer.{code}")), code.to_owned())
        } else if customer_codes.contains("00") {
            (seed_id("valery.customer.00"), "00".to_owned())
        } else {
            continue;
        };
        let issue_raw = text(row, 5);
        let issue_text = if issue_raw.len() >= 10 {
            &issue_raw[..10]
        } else {
            "2026-01-01"
        };
        let created = timestamp(&format!("{issue_text}T09:00:00Z"));
        let reference_number = number_by_document
            .get(document.trim())
            .cloned()
            .unwrap_or_else(|| trim(document, 100));
        transactions.push(BalanceTxRow {
            id: seed_id(&format!("valery.balance-transaction.{document}")),
            customer_id,
            kind: "INVOICES".into(),
            amount: balance.clone(),
            reference_type: "INVOICES".into(),
            number: Some(reference_number.clone()),
            reference_number: Some(reference_number),
            created_by: admin,
            created_at: created.clone(),
        });
        let entry = totals.entry(customer_id).or_insert((balance_code, zero(), created));
        entry.1 = entry.1.clone() + balance;
    }
    for chunk in transactions.chunks(500) {
        db::query!(
            "INSERT INTO balance_transactions (id, customer_id, type, amount, reference_type, number, reference_number, created_by, created_at)
             VALUES {...chunk(id, customer_id, kind, amount, reference_type, number, reference_number, created_by, created_at)}
             ON CONFLICT DO NOTHING"
        ).insert().await?;
    }
    let balances: Vec<BalanceUpsertRow> = totals
        .into_iter()
        .map(|(customer_id, (code, total, created))| BalanceUpsertRow {
            id: seed_id(&format!("valery.customer-balance.{code}")),
            customer_id,
            total_balance: total,
            created_at: created.clone(),
            updated_at: created,
        })
        .collect();
    for chunk in balances.chunks(500) {
        db::query!(
            "INSERT INTO customer_balances (id, customer_id, total_balance, created_at, updated_at)
             VALUES {...chunk(id, customer_id, total_balance, created_at, updated_at)}
             ON CONFLICT (customer_id) DO UPDATE SET total_balance = customer_balances.total_balance + EXCLUDED.total_balance, updated_at = EXCLUDED.updated_at"
        ).insert().await?;
    }
    let count: i64 = db::query!("SELECT COUNT(*) FROM balance_transactions")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    let next = (count + 1).max(1) as i32;
    db::query!(
        "INSERT INTO balance_tx_sequence (year, next_value) VALUES (2026, {next})
         ON CONFLICT (year) DO UPDATE SET next_value = EXCLUDED.next_value"
    )
    .insert()
    .await?;
    Ok(())
}
