use app::features::sales::invoices::domain::entity::{
    credit_note::CreditNote, debit_note::DebitNote, invoice::Invoice, invoice_line::InvoiceLine,
    invoice_line_allocation::InvoiceLineAllocation, r#return::Return,
};
use app::features::sales::invoices::domain::exceptions::InvoiceError;
use uuid::Uuid;

fn line(quantity: f64, unit_price: f64) -> InvoiceLine {
    InvoiceLine::create(
        Uuid::new_v4(),
        "Product".into(),
        "P001".into(),
        quantity,
        unit_price,
        vec![InvoiceLineAllocation::create(Uuid::new_v4(), quantity)],
    )
}

fn invoice_with_lines(lines: Vec<InvoiceLine>) -> Invoice {
    invoice_with_payment("CREDIT", lines)
}

fn invoice_with_payment(payment_type: &str, lines: Vec<InvoiceLine>) -> Invoice {
    Invoice::create(
        "INV-2026-00001".into(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        payment_type.into(),
        Some("Notes".into()),
        lines,
        "2026-01-01".into(),
        "2026-01-31".into(),
    )
    .expect("invoice")
}

#[test]
fn create_computes_subtotal_and_starts_as_draft() {
    let invoice = invoice_with_lines(vec![line(2.0, 10.0), line(3.0, 5.0)]);
    assert_eq!(invoice.status(), "DRAFT");
    assert_eq!(invoice.subtotal(), 35.0);
    assert_eq!(invoice.returned_total(), 0.0);
    assert_eq!(invoice.return_status(), None);
    assert_eq!(invoice.lines().len(), 2);
    assert_eq!(invoice.payment_type(), "CREDIT");
    assert_eq!(invoice.notes(), Some("Notes"));
}

#[test]
fn create_rejects_invoice_without_lines() {
    let error = Invoice::create(
        "INV".into(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        "CASH".into(),
        None,
        Vec::new(),
        "2026-01-01".into(),
        "2026-01-01".into(),
    )
    .expect_err("empty invoice");
    assert!(matches!(error, InvoiceError::Validation(_)));
}

#[test]
fn update_replaces_lines_and_recalculates_subtotal_only_in_draft() {
    let mut invoice = invoice_with_lines(vec![line(1.0, 10.0)]);
    invoice
        .update("CASH".into(), Some("Updated".into()), vec![line(4.0, 2.5)])
        .expect("updated");
    assert_eq!(invoice.payment_type(), "CASH");
    assert_eq!(invoice.subtotal(), 10.0);
    assert_eq!(invoice.notes(), Some("Updated"));

    invoice.confirm().expect("confirm");
    let error = invoice
        .update("CASH".into(), None, vec![line(1.0, 1.0)])
        .expect_err("non-draft");
    assert!(matches!(error, InvoiceError::InvalidState(_)));
}

#[test]
fn update_rejects_empty_lines() {
    let mut invoice = invoice_with_lines(vec![line(1.0, 10.0)]);
    let error = invoice.update("CASH".into(), None, Vec::new()).expect_err("empty");
    assert!(matches!(error, InvoiceError::Validation(_)));
    assert_eq!(invoice.subtotal(), 10.0);
}

#[test]
fn update_dates_rejects_due_date_before_issue_date() {
    let mut invoice = invoice_with_lines(vec![line(1.0, 10.0)]);
    let error = invoice
        .update_dates("2026-02-01".into(), "2026-01-01".into())
        .expect_err("invalid dates");
    assert!(matches!(error, InvoiceError::Validation(_)));
    invoice
        .update_dates("2026-02-01".into(), "2026-02-15".into())
        .expect("valid dates");
    assert_eq!(invoice.issue_date(), "2026-02-01");
    assert_eq!(invoice.due_date(), "2026-02-15");
}

#[test]
fn confirm_moves_cash_invoice_to_paid_and_credit_to_pending() {
    let mut cash = invoice_with_payment("CASH", vec![line(1.0, 10.0)]);
    cash.confirm().expect("confirmed");
    assert_eq!(cash.status(), "PAID");

    let mut credit = Invoice::create(
        "INV-2".into(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        "CREDIT".into(),
        None,
        vec![line(1.0, 10.0)],
        "2026-01-01".into(),
        "2026-01-01".into(),
    )
    .expect("invoice");
    credit.confirm().expect("confirmed");
    assert_eq!(credit.status(), "PENDING_PAYMENT");
    assert!(matches!(
        credit.confirm().expect_err("double confirm"),
        InvoiceError::InvalidState(_)
    ));
}

#[test]
fn cancel_requires_reason_and_blocks_cancelled_or_fully_returned() {
    let mut invoice = invoice_with_lines(vec![line(1.0, 10.0)]);
    assert!(matches!(
        invoice.cancel("  ").expect_err("blank"),
        InvoiceError::Validation(_)
    ));
    invoice.cancel("Customer request").expect("cancelled");
    assert_eq!(invoice.status(), "CANCELLED");
    assert_eq!(invoice.cancelled_reason(), Some("Customer request"));
    assert!(matches!(
        invoice.cancel("Again").expect_err("already cancelled"),
        InvoiceError::InvalidState(_)
    ));

    let mut full = Invoice::reconstitute(
        Uuid::new_v4(),
        "INV-3".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        "FULLY_RETURNED".into(),
        "CASH".into(),
        None,
        10.0,
        10.0,
        Some("FULL".into()),
        None,
        None,
        "2026-01-01".into(),
        "2026-01-01".into(),
        vec![line(1.0, 10.0)],
        String::new(),
        String::new(),
    );
    assert!(matches!(
        full.cancel("Nope").expect_err("fully returned"),
        InvoiceError::InvalidState(_)
    ));
}

#[test]
fn ensure_deletable_only_allows_draft() {
    let draft = invoice_with_lines(vec![line(1.0, 10.0)]);
    draft.ensure_deletable().expect("draft deletable");
    let mut confirmed = invoice_with_lines(vec![line(1.0, 10.0)]);
    confirmed.confirm().expect("confirm");
    assert!(matches!(
        confirmed.ensure_deletable().expect_err("not deletable"),
        InvoiceError::InvalidState(_)
    ));
}

#[test]
fn calculate_total_respects_returns_credit_and_debit() {
    let invoice = invoice_with_lines(vec![line(2.0, 10.0)]);
    assert_eq!(invoice.calculate_total(0.0, 0.0), 20.0);
    assert_eq!(invoice.calculate_total(5.0, 2.0), 17.0);

    let fully_returned = Invoice::reconstitute(
        Uuid::new_v4(),
        "INV-4".into(),
        None,
        None,
        Vec::new(),
        Vec::new(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        "FULLY_RETURNED".into(),
        "CASH".into(),
        None,
        20.0,
        20.0,
        Some("FULL".into()),
        None,
        None,
        "2026-01-01".into(),
        "2026-01-01".into(),
        vec![line(2.0, 10.0)],
        String::new(),
        String::new(),
    );
    assert_eq!(fully_returned.calculate_total(0.0, 0.0), 0.0);
}

#[test]
fn aggregate_owns_credit_debit_notes_and_returns() {
    let mut invoice = invoice_with_lines(vec![line(2.0, 10.0)]);
    let customer_id = invoice.customer_id();
    let credit = CreditNote::reconstitute(
        Uuid::new_v4(),
        "CN-2026-0001".into(),
        customer_id,
        invoice.id(),
        5.0,
        "Discount".into(),
        Uuid::new_v4(),
        "Admin".into(),
        "2026-01-01T08:00:00".into(),
        "2026-01-01T08:00:00".into(),
    );
    let debit = DebitNote::reconstitute(
        Uuid::new_v4(),
        "DN-2026-0001".into(),
        customer_id,
        invoice.id(),
        2.0,
        "Fee".into(),
        Uuid::new_v4(),
        "Admin".into(),
        "2026-01-01T08:00:00".into(),
        "2026-01-01T08:00:00".into(),
    );
    let returned = Return::reconstitute(
        Uuid::new_v4(),
        "RET-2026-0001".into(),
        invoice.id(),
        customer_id,
        "MANUAL".into(),
        "Broken".into(),
        10.0,
        Uuid::new_v4(),
        "Admin".into(),
        Vec::new(),
        "2026-01-01T08:00:00".into(),
        "2026-01-01T08:00:00".into(),
        "ACTIVE".into(),
        None,
        None,
        None,
    );
    invoice.add_credit_note(credit).expect("credit note");
    invoice.add_debit_note(debit).expect("debit note");
    invoice.add_return(returned).expect("return");
    assert_eq!(invoice.credit_notes().len(), 1);
    assert_eq!(invoice.debit_notes().len(), 1);
    assert_eq!(invoice.returns().len(), 1);

    let mut cancelled = invoice_with_lines(vec![line(1.0, 10.0)]);
    cancelled.cancel("Void").expect("cancel");
    let note = CreditNote::reconstitute(
        Uuid::new_v4(),
        "CN-2026-0002".into(),
        customer_id,
        cancelled.id(),
        1.0,
        "Discount".into(),
        Uuid::new_v4(),
        "Admin".into(),
        String::new(),
        String::new(),
    );
    assert!(matches!(
        cancelled.add_credit_note(note).expect_err("cancelled"),
        InvoiceError::InvalidState(_)
    ));
}
