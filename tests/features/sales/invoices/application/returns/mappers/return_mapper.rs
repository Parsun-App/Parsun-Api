use app::features::sales::invoices::application::returns::mappers::return_mapper::ReturnMapper;
use app::features::sales::invoices::domain::entity::{
    r#return::{Return, ReturnListProjection},
    return_line::ReturnLine,
    return_line_allocation::ReturnLineAllocation,
};
use uuid::Uuid;

#[test]
fn maps_return_response_with_lines_and_allocations() {
    let warehouse_id = Uuid::new_v4();
    let returned = Return::reconstitute(
        Uuid::new_v4(),
        "RET-2026-0001".into(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        "MANUAL".into(),
        "Damaged".into(),
        20.0,
        Uuid::new_v4(),
        "User".into(),
        vec![ReturnLine::create(
            Uuid::new_v4(),
            Uuid::new_v4(),
            2.0,
            10.0,
            20.0,
            vec![ReturnLineAllocation::reconstitute(
                Uuid::new_v4(),
                warehouse_id,
                "Main".into(),
                2.0,
            )],
        )],
        "2026-01-01T08:00:00".into(),
        "2026-01-02T08:00:00".into(),
        "ACTIVE".into(),
        None,
        None,
        None,
    );

    let response = ReturnMapper::to_response(&returned, "INV-2026-00001", "Customer", "J-12345678-9");
    assert_eq!(response.return_number, "RET-2026-0001");
    assert_eq!(response.invoice_number, "INV-2026-00001");
    assert_eq!(response.customer_name, "Customer");
    assert_eq!(response.customer_rif, "J-12345678-9");
    assert_eq!(response.lines.len(), 1);
    assert_eq!(response.lines[0].allocations[0].warehouse_name, "Main");
    assert_eq!(response.lines[0].allocations[0].allocated, 2.0);
}

#[test]
fn maps_return_list_projection() {
    let projection = ReturnListProjection {
        id: Uuid::new_v4(),
        return_number: "RET-2026-0002".into(),
        invoice_id: Uuid::new_v4(),
        invoice_number: "INV-2026-00002".into(),
        customer_id: Uuid::new_v4(),
        customer_name: "Customer".into(),
        return_type: "AUTOMATIC".into(),
        reason: "Cancelled".into(),
        total: 15.0,
        line_count: 2,
        status: "ACTIVE".into(),
        created_at: "2026-01-01T08:00:00".into(),
    };
    let response = ReturnMapper::to_list_response(&projection);
    assert_eq!(response.id, projection.id);
    assert_eq!(response.return_number, "RET-2026-0002");
    assert_eq!(response.line_count, 2);
    assert_eq!(response.total, 15.0);
}
