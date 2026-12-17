use app::features::sales::quotes::domain::{
    entity::{quote::Quote, quote_line::QuoteLine},
    exceptions::QuoteError,
};
use uuid::Uuid;

fn sample_line(quantity: f64, price: f64) -> QuoteLine {
    QuoteLine::create(
        Uuid::new_v4(),
        "Harina".into(),
        "P-001".into(),
        Some(Uuid::new_v4()),
        quantity,
        price,
    )
}

fn draft_quote(lines: Vec<QuoteLine>) -> Quote {
    Quote::create(
        "PRE-2026-0001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        Some(Uuid::new_v4()),
        Some("Gabriel".into()),
        Some("2026-12-31".into()),
        Some("Notas".into()),
        lines,
    )
    .expect("quote")
}

fn reconstituted(status: &str, lines: Vec<QuoteLine>) -> Quote {
    Quote::reconstitute(
        Uuid::new_v4(),
        "PRE-2026-0001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        status.into(),
        None,
        None,
        100.0,
        None,
        None,
        None,
        None,
        None,
        None,
        lines,
        "2026-01-01T10:00:00".into(),
        "2026-01-01T10:00:00".into(),
    )
}

#[test]
fn create_starts_draft_with_sum_of_line_totals() {
    let quote = draft_quote(vec![sample_line(2.0, 10.0), sample_line(1.0, 5.5)]);

    assert_eq!(quote.quote_number(), "PRE-2026-0001");
    assert_eq!(quote.status(), "DRAFT");
    assert_eq!(quote.subtotal(), 25.5);
    assert_eq!(quote.lines().len(), 2);
    assert!(quote.can_be_modified());
    assert!(quote.order_id().is_none());
    assert!(quote.invoice_id().is_none());
}

#[test]
fn create_rejects_empty_lines() {
    let error = Quote::create(
        "PRE-2026-0001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        None,
        None,
        Vec::new(),
    )
    .expect_err("empty");
    assert!(matches!(error, QuoteError::Validation(_)));
}

#[test]
fn replace_lines_recomputes_subtotal_only_when_draft() {
    let mut quote = draft_quote(vec![sample_line(1.0, 10.0)]);
    quote.replace_lines(vec![sample_line(5.0, 4.0)]).expect("replace");
    assert_eq!(quote.subtotal(), 20.0);
    assert_eq!(quote.lines().len(), 1);

    let mut confirmed = reconstituted("CONVERTED_TO_ORDER", vec![sample_line(1.0, 10.0)]);
    let error = confirmed
        .replace_lines(vec![sample_line(2.0, 3.0)])
        .expect_err("locked");
    assert!(matches!(error, QuoteError::State(_)));
}

#[test]
fn cancel_requires_reason_and_draft_state() {
    let mut quote = draft_quote(vec![sample_line(1.0, 10.0)]);
    let error = quote.cancel("   ").expect_err("blank reason");
    assert!(matches!(error, QuoteError::Validation(_)));
    assert_eq!(quote.status(), "DRAFT");

    quote.cancel("Cliente desistio").expect("cancel");
    assert_eq!(quote.status(), "CANCELLED");
    assert_eq!(quote.cancelled_reason(), Some("Cliente desistio"));

    let error = quote.cancel("Otra vez").expect_err("already cancelled");
    assert!(matches!(error, QuoteError::State(_)));
}

#[test]
fn convert_transitions_record_references_and_reject_locked_quotes() {
    let mut quote = draft_quote(vec![sample_line(1.0, 10.0)]);
    let order_id = Uuid::new_v4();
    quote
        .mark_converted_to_order(order_id, "ORD-2026-00001".into())
        .expect("order");
    assert_eq!(quote.status(), "CONVERTED_TO_ORDER");
    assert_eq!(quote.order_id(), Some(order_id));
    assert_eq!(quote.order_number(), Some("ORD-2026-00001"));
    assert!(!quote.can_be_modified());
    let error = quote
        .mark_converted_to_invoice(Uuid::new_v4(), "INV-2026-00001".into())
        .expect_err("locked");
    assert!(matches!(error, QuoteError::State(_)));

    let mut invoice_quote = draft_quote(vec![sample_line(1.0, 10.0)]);
    let invoice_id = Uuid::new_v4();
    invoice_quote
        .mark_converted_to_invoice(invoice_id, "INV-2026-00002".into())
        .expect("invoice");
    assert_eq!(invoice_quote.status(), "CONVERTED_TO_INVOICE");
    assert_eq!(invoice_quote.invoice_id(), Some(invoice_id));
    assert_eq!(invoice_quote.invoice_number(), Some("INV-2026-00002"));
}

#[test]
fn customer_draft_is_modifiable_and_keeps_snapshot_fields() {
    let quote = reconstituted("CUSTOMER_DRAFT", vec![sample_line(1.0, 10.0)]);
    assert!(quote.can_be_modified());
    assert_eq!(quote.customer_name(), "Cliente");
    assert_eq!(quote.customer_rif(), "J-12345678-9");
    assert_eq!(quote.subtotal(), 100.0);
    assert_eq!(quote.cancelled_reason(), None);
}
