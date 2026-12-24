use app::features::portal::application::domain::entity::Invoice;
use laravel::numeric::Decimal;
use uuid::Uuid;

fn invoice(
    status: &str,
    subtotal: Decimal,
    returned: Decimal,
    credit: Decimal,
    debit: Decimal,
    paid: Decimal,
) -> Invoice {
    Invoice {
        id: Uuid::new_v4(),
        invoice_number: "INV-2026-00001".into(),
        customer_id: Uuid::new_v4(),
        customer_name: "Cliente".into(),
        customer_rif: "J-12345678-9".into(),
        created_by: None,
        created_by_name: None,
        order_id: None,
        order_number: None,
        status: status.into(),
        payment_type: Some("CREDIT".into()),
        notes: None,
        subtotal,
        returned_total: returned,
        return_status: None,
        credit_applied: credit,
        debit_applied: debit,
        paid_amount: paid,
        pending_approval_amount: Decimal::from(0),
        cancelled_at: None,
        cancelled_reason: None,
        created_at: String::new(),
        updated_at: String::new(),
        issue_date: None,
        due_date: None,
        lines: Vec::new(),
    }
}

#[test]
fn total_and_balance_apply_returns_notes_and_payments() {
    let inv = invoice(
        "PARTIALLY_PAID",
        Decimal::from(100),
        Decimal::from(10),
        Decimal::from(5),
        Decimal::from(2),
        Decimal::from(30),
    );
    assert_eq!(inv.total(), Decimal::from(87));
    assert_eq!(inv.balance(), Decimal::from(57));

    let mut fully_returned = invoice(
        "FULLY_RETURNED",
        Decimal::from(100),
        Decimal::from(100),
        Decimal::from(0),
        Decimal::from(0),
        Decimal::from(0),
    );
    fully_returned.return_status = Some("FULL".into());
    assert_eq!(fully_returned.total(), Decimal::from(0));

    let mut returned_with_debit = invoice(
        "PENDING_PAYMENT",
        Decimal::from(100),
        Decimal::from(100),
        Decimal::from(0),
        Decimal::from(5),
        Decimal::from(0),
    );
    returned_with_debit.return_status = Some("FULL".into());
    assert_eq!(returned_with_debit.total(), Decimal::from(5));
}

#[test]
fn total_with_partial_return_status_is_not_zeroed() {
    let mut inv = invoice(
        "PENDING_PAYMENT",
        Decimal::from(100),
        Decimal::from(20),
        Decimal::from(0),
        Decimal::from(0),
        Decimal::from(0),
    );
    inv.return_status = Some("PARTIAL".into());
    assert_eq!(inv.total(), Decimal::from(80));
    assert_eq!(inv.balance(), Decimal::from(80));
}

#[test]
fn status_label_maps_known_statuses() {
    assert_eq!(
        invoice(
            "DRAFT",
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0)
        )
        .status_label(),
        "Borrador"
    );
    assert_eq!(
        invoice(
            "PAID",
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0)
        )
        .status_label(),
        "Pagada"
    );
    assert_eq!(
        invoice(
            "PENDING_PAYMENT",
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0)
        )
        .status_label(),
        "Pendiente de Pago"
    );
    assert_eq!(
        invoice(
            "PARTIALLY_PAID",
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0)
        )
        .status_label(),
        "Parcialmente Pagada"
    );
    assert_eq!(
        invoice(
            "CANCELLED",
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0)
        )
        .status_label(),
        "Cancelada"
    );
    assert_eq!(
        invoice(
            "UNKNOWN",
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0),
            Decimal::from(0)
        )
        .status_label(),
        ""
    );
}
