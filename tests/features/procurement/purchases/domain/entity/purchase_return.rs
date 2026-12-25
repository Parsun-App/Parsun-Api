use app::features::procurement::purchases::domain::{
    entity::{
        purchase_return::PurchaseReturn, purchase_return_line::PurchaseReturnLine,
        purchase_return_line_allocation::PurchaseReturnLineAllocation,
    },
    exceptions::purchase_return_not_found_exception::PurchaseReturnError,
    valueobjects::{
        purchase_return_id::PurchaseReturnId, purchase_return_number::PurchaseReturnNumber,
        purchase_return_type::PurchaseReturnType,
    },
};
use uuid::Uuid;

fn sample_line(quantity: f64, subtotal: f64) -> PurchaseReturnLine {
    PurchaseReturnLine::create(
        Uuid::new_v4(),
        Uuid::new_v4(),
        quantity,
        10.0,
        subtotal,
        vec![PurchaseReturnLineAllocation::create(Uuid::new_v4(), quantity)],
    )
    .expect("line")
}

#[test]
fn create_validates_reason_lines_and_total_match() {
    let number = PurchaseReturnNumber::reconstitute("PRET-2026-0001".into());
    let purchase_id = Uuid::new_v4();
    let supplier_id = Uuid::new_v4();
    let created = PurchaseReturn::create(
        number.clone(),
        purchase_id,
        supplier_id,
        PurchaseReturnType::Manual,
        "Producto defectuoso".into(),
        20.0,
        vec![sample_line(2.0, 20.0)],
        Uuid::new_v4(),
        "Gabriel".into(),
    )
    .expect("return");
    assert_eq!(created.purchase_id(), purchase_id);
    assert_eq!(created.supplier_id(), supplier_id);
    assert_eq!(created.return_number().value(), "PRET-2026-0001");
    assert_eq!(created.return_type(), PurchaseReturnType::Manual);
    assert_eq!(created.reason(), "Producto defectuoso");
    assert_eq!(created.total(), 20.0);
    assert_eq!(created.lines().len(), 1);
    assert_eq!(created.created_by_name(), "Gabriel");

    let error = PurchaseReturn::create(
        number.clone(),
        purchase_id,
        supplier_id,
        PurchaseReturnType::Manual,
        " ".into(),
        20.0,
        vec![sample_line(2.0, 20.0)],
        Uuid::new_v4(),
        "Gabriel".into(),
    )
    .expect_err("blank reason");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));

    let error = PurchaseReturn::create(
        number.clone(),
        purchase_id,
        supplier_id,
        PurchaseReturnType::Manual,
        "Motivo".into(),
        0.0,
        Vec::new(),
        Uuid::new_v4(),
        "Gabriel".into(),
    )
    .expect_err("empty lines");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));

    let error = PurchaseReturn::create(
        number,
        purchase_id,
        supplier_id,
        PurchaseReturnType::Automatic,
        "Motivo".into(),
        99.0,
        vec![sample_line(2.0, 20.0)],
        Uuid::new_v4(),
        "Gabriel".into(),
    )
    .expect_err("total mismatch");
    assert!(matches!(error, PurchaseReturnError::Validation(_)));
}

#[test]
fn reconstitute_preserves_identity_and_timestamps() {
    let id = PurchaseReturnId::generate();
    let purchase_return = PurchaseReturn::reconstitute(
        id,
        PurchaseReturnNumber::reconstitute("PRET-2026-0002".into()),
        Uuid::new_v4(),
        Uuid::new_v4(),
        PurchaseReturnType::Automatic,
        "Motivo".into(),
        10.0,
        vec![sample_line(1.0, 10.0)],
        Uuid::new_v4(),
        "Gabriel".into(),
        "2026-01-01T10:00:00".into(),
        "2026-01-01T10:00:00".into(),
        "ACTIVE".into(),
        None,
        None,
        None,
    );
    assert_eq!(purchase_return.id(), id);
    assert_eq!(purchase_return.return_type(), PurchaseReturnType::Automatic);
    assert_eq!(purchase_return.created_at(), "2026-01-01T10:00:00");
}
