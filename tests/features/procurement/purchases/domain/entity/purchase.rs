use app::features::procurement::purchases::domain::{
    entity::{
        purchase::{Purchase, add_days_to_date},
        purchase_line::PurchaseLine,
        purchase_line_allocation::PurchaseLineAllocation,
    },
    exceptions::PurchaseError,
    valueobjects::{
        payment_type::PaymentType, purchase_id::PurchaseId, purchase_number::PurchaseNumber,
        purchase_status::PurchaseStatus,
    },
};
use uuid::Uuid;

fn line(quantity: f64, unit_cost: f64) -> PurchaseLine {
    PurchaseLine::create(
        Uuid::new_v4(),
        "Harina",
        "P-001",
        quantity,
        unit_cost,
        vec![PurchaseLineAllocation::create(Uuid::new_v4(), quantity).expect("allocation")],
    )
    .expect("line")
}

fn purchase_with(payment_type: PaymentType, lines: Vec<PurchaseLine>) -> Purchase {
    Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        payment_type,
        Some("Notas".into()),
        lines,
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase")
}

fn draft_purchase() -> Purchase {
    purchase_with(PaymentType::Credit, vec![line(2.0, 10.0)])
}

#[test]
fn create_starts_draft_and_computes_subtotal() {
    let purchase = purchase_with(PaymentType::Cash, vec![line(2.0, 10.0), line(1.0, 5.0)]);
    assert_eq!(purchase.purchase_number().value(), "PUR-2026-00001");
    assert_eq!(purchase.status(), PurchaseStatus::Draft);
    assert_eq!(purchase.payment_type(), PaymentType::Cash);
    assert_eq!(purchase.subtotal(), 25.0);
    assert_eq!(purchase.issue_date(), "2026-12-01");
    assert_eq!(purchase.due_date(), "2026-12-31");
    assert_eq!(purchase.returned_total(), 0.0);
    assert_eq!(purchase.effective_status(), "DRAFT");
    assert_eq!(purchase.balance_total(), 25.0);
}

#[test]
fn create_validates_lines_dates_and_defaults_due_date() {
    let error = Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Cash,
        None,
        vec![],
        None,
        None,
    )
    .expect_err("empty");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let error = Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Cash,
        None,
        vec![line(1.0, 10.0)],
        Some("2026-12-10".into()),
        Some("2026-12-09".into()),
    )
    .expect_err("due before issue");
    assert!(matches!(error, PurchaseError::Validation(_)));

    let with_due = Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00002".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Credit,
        None,
        vec![line(1.0, 10.0)],
        Some("2026-12-10".into()),
        None,
    )
    .expect("default due");
    assert_eq!(with_due.due_date(), "2027-01-09");
    assert_eq!(add_days_to_date("2026-02-28", 1), "2026-03-01");
}

#[test]
fn update_and_payment_terms_only_work_in_draft() {
    let mut purchase = draft_purchase();
    purchase
        .update(Some("Actualizado".into()), vec![line(3.0, 10.0)])
        .expect("update");
    assert_eq!(purchase.notes(), Some("Actualizado"));
    assert_eq!(purchase.subtotal(), 30.0);

    let error = purchase.update(None, Vec::new()).expect_err("empty");
    assert!(matches!(error, PurchaseError::Validation(_)));

    purchase
        .update_payment_terms(PaymentType::Cash, Some("2026-11-01".into()), Some("2026-11-02".into()))
        .expect("terms");
    assert_eq!(purchase.payment_type(), PaymentType::Cash);
    assert_eq!(purchase.issue_date(), "2026-11-01");
    let error = purchase
        .update_payment_terms(PaymentType::Cash, Some("2026-11-02".into()), Some("2026-11-01".into()))
        .expect_err("bad dates");
    assert!(matches!(error, PurchaseError::Validation(_)));
    assert_eq!(purchase.payment_type(), PaymentType::Cash);

    purchase.mark_sent().expect("sent");
    let error = purchase.update(None, vec![line(1.0, 1.0)]).expect_err("locked");
    assert!(matches!(error, PurchaseError::InvalidState(_)));
    let error = purchase
        .update_payment_terms(PaymentType::Credit, None, None)
        .expect_err("locked terms");
    assert!(matches!(error, PurchaseError::InvalidState(_)));
}

#[test]
fn fulfillment_transitions_follow_allowed_states() {
    let mut purchase = draft_purchase();
    purchase.mark_manufacturing().expect("manufacturing");
    assert_eq!(purchase.status(), PurchaseStatus::Manufacturing);
    let error = purchase.mark_manufacturing().expect_err("already manufacturing");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    purchase.mark_sent().expect("sent");
    assert_eq!(purchase.status(), PurchaseStatus::Sent);
    purchase.start_receiving().expect("receiving");
    assert_eq!(purchase.status(), PurchaseStatus::Receiving);
    let error = purchase.mark_sent().expect_err("cannot send receiving");
    assert!(matches!(error, PurchaseError::InvalidState(_)));
}

#[test]
fn confirm_maps_payment_type_and_rejects_terminal_states() {
    let mut cash = purchase_with(PaymentType::Cash, vec![line(1.0, 10.0)]);
    cash.confirm().expect("confirm cash");
    assert_eq!(cash.status(), PurchaseStatus::Paid);
    assert!(cash.confirmed_at().is_some());
    let error = cash.confirm().expect_err("confirmed");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    let mut credit = purchase_with(PaymentType::Credit, vec![line(1.0, 10.0)]);
    credit.confirm().expect("confirm credit");
    assert_eq!(credit.status(), PurchaseStatus::Confirmed);
}

#[test]
fn returns_update_totals_status_and_balance() {
    let mut purchase = draft_purchase();
    purchase.register_return(5.0).expect("partial");
    assert_eq!(purchase.returned_total(), 5.0);
    assert_eq!(purchase.return_status(), Some("PARTIAL_RETURN"));
    assert_eq!(purchase.effective_status(), "PARTIAL_RETURN");
    assert_eq!(purchase.balance_total(), 15.0);

    purchase.register_return(15.0).expect("full");
    assert_eq!(purchase.returned_total(), 20.0);
    assert_eq!(purchase.return_status(), Some("FULLY_RETURNED"));
    assert_eq!(purchase.effective_status(), "CANCELLED");
    assert_eq!(purchase.balance_total(), 0.0);

    let error = purchase.register_return(1.0).expect_err("over");
    assert!(matches!(error, PurchaseError::Validation(_)));
    let error = purchase.register_return(0.0).expect_err("zero");
    assert!(matches!(error, PurchaseError::Validation(_)));

    purchase.remove_return(5.0).expect("remove partial");
    assert_eq!(purchase.returned_total(), 15.0);
    assert_eq!(purchase.return_status(), Some("PARTIAL_RETURN"));
    purchase.remove_return(100.0).expect("remove all");
    assert_eq!(purchase.returned_total(), 0.0);
    assert_eq!(purchase.return_status(), None);
    let error = purchase.remove_return(0.0).expect_err("zero remove");
    assert!(matches!(error, PurchaseError::Validation(_)));
}

#[test]
fn cancel_rules_and_delete_only_draft() {
    let mut purchase = draft_purchase();
    let error = purchase.cancel("   ").expect_err("blank");
    assert!(matches!(error, PurchaseError::Validation(_)));
    purchase.cancel("Motivo").expect("cancel");
    assert_eq!(purchase.status(), PurchaseStatus::Cancelled);
    assert_eq!(purchase.cancelled_reason(), Some("Motivo"));
    assert!(purchase.cancelled_at().is_some());
    let error = purchase.cancel("Otra").expect_err("already cancelled");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    let paid = Purchase::reconstitute(
        PurchaseId::generate(),
        PurchaseNumber::reconstitute("PUR-2026-00003".into()),
        Uuid::new_v4(),
        "Proveedor".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Gabriel".into(),
        PurchaseStatus::Paid,
        PaymentType::Cash,
        "2026-12-01".into(),
        "2026-12-31".into(),
        0.0,
        None,
        None,
        10.0,
        None,
        None,
        None,
        vec![line(1.0, 10.0)],
        String::new(),
        String::new(),
    );
    let error = paid.clone().cancel("Motivo").expect_err("paid cannot cancel");
    assert!(matches!(error, PurchaseError::InvalidState(_)));
    let error = paid.delete().expect_err("paid cannot delete");
    assert!(matches!(error, PurchaseError::InvalidState(_)));

    draft_purchase().delete().expect("draft deletable");
}

#[test]
fn aggregate_can_attach_and_expose_purchase_returns() {
    use app::features::procurement::purchases::domain::entity::purchase_return::PurchaseReturn;
    use app::features::procurement::purchases::domain::valueobjects::purchase_return_id::PurchaseReturnId;
    use app::features::procurement::purchases::domain::valueobjects::purchase_return_number::PurchaseReturnNumber;
    use app::features::procurement::purchases::domain::valueobjects::purchase_return_type::PurchaseReturnType;

    let purchase = draft_purchase();
    assert!(purchase.returns().is_empty());
    let returned = PurchaseReturn::reconstitute(
        PurchaseReturnId::of(Uuid::new_v4()),
        PurchaseReturnNumber::of(2026, 1).expect("return number"),
        purchase.id().value(),
        purchase.supplier_id(),
        PurchaseReturnType::Manual,
        "Broken".into(),
        10.0,
        Vec::new(),
        Uuid::new_v4(),
        "Admin".into(),
        String::new(),
        String::new(),
        "ACTIVE".into(),
        None,
        None,
        None,
    );
    let purchase = purchase.with_returns(vec![returned]);
    assert_eq!(purchase.returns().len(), 1);
}
