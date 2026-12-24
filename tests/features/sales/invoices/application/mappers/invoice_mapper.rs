use app::features::sales::invoices::application::dto::response::invoice_detail_response::{NoteInfo, ReturnDetail};
use app::features::sales::invoices::application::mappers::invoice_mapper::InvoiceMapper;
use app::features::sales::invoices::domain::entity::{
    invoice::{Invoice, InvoiceListProjection},
    invoice_line::InvoiceLine,
    invoice_line_allocation::InvoiceLineAllocation,
};
use uuid::Uuid;

fn sample_invoice(status: &str, return_status: Option<&str>) -> Invoice {
    let line = InvoiceLine::create(
        Uuid::new_v4(),
        "Harina".into(),
        "P001".into(),
        2.0,
        10.0,
        vec![InvoiceLineAllocation::reconstitute(
            Uuid::new_v4(),
            Uuid::new_v4(),
            Some("WH1".into()),
            Some("Main".into()),
            2.0,
            5.0,
        )],
    );
    Invoice::reconstitute(
        Uuid::new_v4(),
        "INV-2026-00001".into(),
        None,
        Some("ORD-2026-00001".into()),
        Vec::new(),
        Vec::new(),
        Uuid::new_v4(),
        "Customer".into(),
        "J-12345678-9".into(),
        Uuid::new_v4(),
        "Admin".into(),
        status.into(),
        "CREDIT".into(),
        Some("Notes".into()),
        20.0,
        5.0,
        return_status.map(str::to_owned),
        None,
        None,
        "2026-01-01".into(),
        "2026-01-31".into(),
        vec![line],
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
    )
}

#[test]
fn maps_detail_response_with_notes_and_returns() {
    let invoice = sample_invoice("PENDING_PAYMENT", Some("PARTIAL"));
    let note = NoteInfo {
        id: Uuid::new_v4(),
        note_number: "CN-2026-0001".into(),
        kind: "CREDIT".into(),
        amount: 2.0,
        reason: "Discount".into(),
        application_date: "2026-01-03".into(),
    };
    let returned = ReturnDetail {
        id: Uuid::new_v4(),
        return_number: "RET-2026-0001".into(),
        return_type: "MANUAL".into(),
        reason: "Damaged".into(),
        total: 5.0,
        created_at: "2026-01-04".into(),
        created_by_name: "User".into(),
        lines: Vec::new(),
    };
    let response = InvoiceMapper::to_detail_response(&invoice, 2.0, 1.0, vec![note], vec![returned]);

    assert_eq!(response.id, invoice.id());
    assert_eq!(response.invoice_number, "INV-2026-00001");
    assert_eq!(response.customer_name, "Customer");
    assert_eq!(response.status_label, "Pendiente de Pago");
    assert_eq!(response.order_number.as_deref(), Some("ORD-2026-00001"));
    assert_eq!(response.subtotal, 20.0);
    assert_eq!(response.total, 20.0 - 5.0 - 2.0 + 1.0);
    assert_eq!(response.notes_list.len(), 1);
    assert_eq!(response.returns.len(), 1);
    assert_eq!(response.lines.len(), 1);
    assert_eq!(response.lines[0].product_name, "Harina");
    assert_eq!(response.lines[0].warehouse_allocations.len(), 1);
    assert_eq!(response.lines[0].warehouse_allocations[0].available, 5.0);
}

#[test]
fn list_total_keeps_debit_notes_when_invoice_is_fully_returned() {
    let projection = InvoiceListProjection {
        id: Uuid::new_v4(),
        invoice_number: "INV-2026-00003".into(),
        customer_id: Uuid::new_v4(),
        customer_name: "Customer".into(),
        status: "PENDING_PAYMENT".into(),
        payment_type: "CREDIT".into(),
        subtotal: 50.0,
        returned_total: 50.0,
        return_status: Some("FULL".into()),
        order_id: None,
        order_number: None,
        created_at: "2026-01-01T08:00:00".into(),
        issue_date: "2026-01-01".into(),
        due_date: "2026-01-01".into(),
        line_count: 1,
        paid_amount: 0.0,
        credit_applied: 0.0,
        debit_applied: 5.0,
        overdue: false,
    };
    let response = InvoiceMapper::to_list_response(&projection);
    assert_eq!(response.total, 5.0);
    assert_eq!(response.status_label, "Pendiente de Pago");
}

#[test]
fn maps_list_response_and_zeroes_total_when_fully_returned() {
    let projection = InvoiceListProjection {
        id: Uuid::new_v4(),
        invoice_number: "INV-2026-00002".into(),
        customer_id: Uuid::new_v4(),
        customer_name: "Customer".into(),
        status: "FULLY_RETURNED".into(),
        payment_type: "CASH".into(),
        subtotal: 50.0,
        returned_total: 50.0,
        return_status: Some("FULL".into()),
        order_id: None,
        order_number: None,
        created_at: "2026-01-01T08:00:00".into(),
        issue_date: "2026-01-01".into(),
        due_date: "2026-01-01".into(),
        line_count: 1,
        paid_amount: 0.0,
        credit_applied: 0.0,
        debit_applied: 0.0,
        overdue: false,
    };
    let response = InvoiceMapper::to_list_response(&projection);
    assert_eq!(response.status_label, "Totalmente Devuelta");
    assert_eq!(response.total, 0.0);
    assert_eq!(response.line_count, 1);
    assert!(!response.overdue);
}
