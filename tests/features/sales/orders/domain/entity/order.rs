use app::features::sales::orders::domain::{
    entity::{order::Order, order_line::OrderLine, order_line_allocation::OrderLineAllocation},
    exceptions::OrderError,
};
use uuid::Uuid;

fn sample_line(quantity: f64, price: f64, with_allocation: bool) -> OrderLine {
    let allocations = if with_allocation {
        vec![OrderLineAllocation::create(Uuid::new_v4(), quantity)]
    } else {
        Vec::new()
    };
    OrderLine::create(
        Uuid::new_v4(),
        "Harina".into(),
        "P-001".into(),
        None,
        quantity,
        price,
        false,
        None,
        None,
        quantity,
        allocations,
    )
}

fn draft_order(lines: Vec<OrderLine>) -> Order {
    Order::create(
        "ORD-2026-00001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        Some(Uuid::new_v4()),
        Some("Gabriel".into()),
        Some("Notas".into()),
        lines,
    )
    .expect("order")
}

fn reconstituted(status: &str, lines: Vec<OrderLine>) -> Order {
    Order::reconstitute(
        Uuid::new_v4(),
        "ORD-2026-00001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        status.into(),
        None,
        50.0,
        None,
        None,
        None,
        None,
        lines,
        String::new(),
        String::new(),
    )
}

#[test]
fn create_starts_draft_with_subtotal() {
    let order = draft_order(vec![sample_line(2.0, 10.0, true), sample_line(1.0, 5.0, true)]);
    assert_eq!(order.order_number(), "ORD-2026-00001");
    assert_eq!(order.status(), "DRAFT");
    assert_eq!(order.subtotal(), 25.0);
    assert!(order.is_draft());
    assert!(order.invoice_id().is_none());
}

#[test]
fn create_rejects_empty_lines() {
    let error = Order::create(
        "ORD-2026-00001".into(),
        Uuid::new_v4(),
        "Cliente".into(),
        "J-12345678-9".into(),
        None,
        None,
        None,
        Vec::new(),
    )
    .expect_err("empty");
    assert!(matches!(error, OrderError::Validation(_)));
}

#[test]
fn update_replaces_notes_and_lines_only_for_draft() {
    let mut order = draft_order(vec![sample_line(1.0, 10.0, true)]);
    order
        .update(Some("nuevas".into()), vec![sample_line(3.0, 4.0, true)])
        .expect("update");
    assert_eq!(order.notes(), Some("nuevas"));
    assert_eq!(order.subtotal(), 12.0);

    let error = order.update(None, Vec::new()).expect_err("empty lines");
    assert!(matches!(error, OrderError::Validation(_)));
    assert_eq!(order.lines().len(), 1);

    let mut confirmed = reconstituted("CONFIRMED", vec![sample_line(1.0, 10.0, true)]);
    let error = confirmed
        .update(Some("x".into()), vec![sample_line(1.0, 5.0, true)])
        .expect_err("locked");
    assert!(matches!(error, OrderError::InvalidState(_)));
}

#[test]
fn confirm_transitions_draft_and_requires_allocations_for_customer_draft() {
    let mut order = draft_order(vec![sample_line(1.0, 10.0, true)]);
    order.confirm().expect("confirm");
    assert_eq!(order.status(), "CONFIRMED");
    let error = order.confirm().expect_err("already confirmed");
    assert!(matches!(error, OrderError::InvalidState(_)));

    let mut customer_draft = reconstituted("CUSTOMER_DRAFT", vec![sample_line(1.0, 10.0, false)]);
    let error = customer_draft.confirm().expect_err("needs allocations");
    assert!(matches!(error, OrderError::InvalidState(_)));

    let mut customer_draft = reconstituted("CUSTOMER_DRAFT", vec![sample_line(1.0, 10.0, true)]);
    customer_draft.confirm().expect("confirm customer draft");
    assert_eq!(customer_draft.status(), "CONFIRMED");
}

#[test]
fn cancel_allows_draft_or_confirmed_and_requires_reason() {
    let mut draft = draft_order(vec![sample_line(1.0, 10.0, true)]);
    let error = draft.cancel("   ").expect_err("blank");
    assert!(matches!(error, OrderError::Validation(_)));
    draft.cancel("Cliente desistio").expect("cancel");
    assert_eq!(draft.status(), "CANCELLED");
    assert_eq!(draft.cancelled_reason(), Some("Cliente desistio"));

    let mut confirmed = reconstituted("CONFIRMED", vec![sample_line(1.0, 10.0, true)]);
    confirmed.cancel("motivo").expect("cancel confirmed");
    assert_eq!(confirmed.status(), "CANCELLED");

    let mut invoiced = reconstituted("INVOICED", vec![sample_line(1.0, 10.0, true)]);
    let error = invoiced.cancel("motivo").expect_err("cannot cancel invoiced");
    assert!(matches!(error, OrderError::InvalidState(_)));
}

#[test]
fn mark_as_invoiced_requires_confirmed() {
    let mut draft = draft_order(vec![sample_line(1.0, 10.0, true)]);
    let invoice_id = Uuid::new_v4();
    let error = draft
        .mark_as_invoiced(invoice_id, "INV-2026-00001".into())
        .expect_err("draft");
    assert!(matches!(error, OrderError::InvalidState(_)));

    let mut confirmed = reconstituted("CONFIRMED", vec![sample_line(1.0, 10.0, true)]);
    confirmed
        .mark_as_invoiced(invoice_id, "INV-2026-00001".into())
        .expect("invoice");
    assert_eq!(confirmed.status(), "INVOICED");
    assert_eq!(confirmed.invoice_id(), Some(invoice_id));
    assert_eq!(confirmed.invoice_number(), Some("INV-2026-00001"));
}

#[test]
fn ensure_deletable_only_draft() {
    let draft = draft_order(vec![sample_line(1.0, 10.0, true)]);
    draft.ensure_deletable().expect("deletable");

    let confirmed = reconstituted("CONFIRMED", vec![sample_line(1.0, 10.0, true)]);
    let error = confirmed.ensure_deletable().expect_err("not deletable");
    assert!(matches!(error, OrderError::CannotDelete(_, _)));
}
