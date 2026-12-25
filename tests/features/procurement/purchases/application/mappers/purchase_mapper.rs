use std::collections::HashMap;

use app::features::procurement::purchases::{
    application::{
        mappers::purchase_mapper::PurchaseMapper,
        ports::out::purchase_warehouse_gateway::{Stock, Warehouse},
    },
    domain::{
        entity::{purchase::Purchase, purchase_line::PurchaseLine, purchase_line_allocation::PurchaseLineAllocation},
        valueobjects::{payment_type::PaymentType, purchase_number::PurchaseNumber},
    },
};
use uuid::Uuid;

#[test]
fn maps_detail_status_balance_allocations_and_stock_items() {
    let warehouse_id = Uuid::new_v4();
    let product_id = Uuid::new_v4();
    let allocation = PurchaseLineAllocation::create(warehouse_id, 2.0).expect("allocation");
    let line = PurchaseLine::create(product_id, "Harina", "P-001", 2.0, 10.0, vec![allocation]).expect("line");
    let line_id = line.id().value();
    let mut purchase = Purchase::create(
        PurchaseNumber::reconstitute("PUR-2026-00001".into()),
        Uuid::new_v4(),
        "Proveedor",
        "J-12345678-9",
        Uuid::new_v4(),
        "Gabriel",
        PaymentType::Credit,
        Some("Notas".into()),
        vec![line],
        Some("2026-12-01".into()),
        Some("2026-12-31".into()),
    )
    .expect("purchase");
    purchase.register_return(5.0).expect("return");

    let warehouses = HashMap::from([(
        warehouse_id,
        Warehouse {
            id: warehouse_id,
            code: "W-01".into(),
            name: "Principal".into(),
        },
    )]);
    let stocks = HashMap::from([(
        product_id,
        vec![Stock {
            warehouse_id,
            quantity: 9.0,
            reserved: 2.0,
            available: 7.0,
            minimum_stock: 0.0,
        }],
    )]);
    let returned = HashMap::from([(line_id, 1.0)]);

    let detail = PurchaseMapper::to_detail_response(&purchase, &warehouses, &stocks, 4.0, &returned);
    assert_eq!(detail.purchase_number, "PUR-2026-00001");
    assert_eq!(detail.status, "PARTIAL_RETURN");
    assert_eq!(detail.subtotal, 20.0);
    assert_eq!(detail.returned_total, 5.0);
    assert_eq!(detail.total_paid, 4.0);
    assert_eq!(detail.balance, 11.0);
    assert_eq!(detail.lines[0].returned_quantity, 1.0);
    assert_eq!(detail.lines[0].allocations[0].warehouse_code, "W-01");
    assert_eq!(detail.lines[0].allocations[0].warehouse_name, "Principal");
    assert_eq!(detail.lines[0].stock_items[0].available, 7.0);

    let list = PurchaseMapper::to_list_response(&purchase, 1);
    assert_eq!(list.purchase_number, "PUR-2026-00001");
    assert_eq!(list.line_count, 1);
    assert_eq!(list.status, "PARTIAL_RETURN");
    assert_eq!(list.subtotal, 20.0);
}
