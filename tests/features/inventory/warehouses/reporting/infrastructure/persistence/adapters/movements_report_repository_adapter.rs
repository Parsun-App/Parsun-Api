use app::features::inventory::warehouses::reporting::application::dto::query::model::movements_pdf_query::MovementsPdfQuery;
use app::features::inventory::warehouses::reporting::application::ports::out::movements_report_repository_port::MovementsReportRepositoryPort;
use app::features::inventory::warehouses::reporting::infrastructure::persistence::adapters::movements_report_repository_adapter::MovementsReportRepositoryAdapter;
use app::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use laravel::testing::prelude::*;

use crate::support::auth::admin_token;
use crate::support::fixtures::unique_name;
use crate::warehouses::{create_test_product, create_warehouse_fixture};

#[laravel::test]
async fn returns_movement_rows_with_filters(app: Application) {
    let adapter = MovementsReportRepositoryAdapter::new();
    let warehouse_name = unique_name("Movement Report Warehouse");
    let warehouse_id =
        create_warehouse_fixture(&app, &unique_name("MovRepWH").replace(' ', "-"), &warehouse_name).await;
    let product_id = create_test_product(&app, "MovRep").await;
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/entry"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "quantity": 8, "notes": "Initial load" }]
        }))
        .await
        .assert_created();
    app.post(&format!("/api/warehouses/{warehouse_id}/stock/adjustment"))
        .token(admin_token())
        .json(json!({
            "items": [{ "productId": product_id.to_string(), "adjustment": -3 }],
            "notes": "Count"
        }))
        .await
        .assert_created();

    let all = adapter
        .find_all_for_pdf(&MovementsPdfQuery {
            warehouse_ids: vec![warehouse_id],
            product_id: Some(product_id),
            category_ids: Vec::new(),
            movement_types: Vec::new(),
            date_from: Some("2000-01-01".into()),
            date_to: Some("2100-01-01".into()),
        })
        .await
        .expect("all");
    assert_eq!(all.len(), 2);
    assert!(
        all.iter()
            .any(|row| row.movement_type == "ENTRY" && row.notes.as_deref() == Some("Initial load"))
    );
    assert!(
        all.iter()
            .any(|row| row.movement_type == "ADJUSTMENT" && row.quantity == 3.0)
    );
    assert!(all.iter().all(|row| row.warehouse_name == warehouse_name));
    assert!(all.iter().all(|row| !row.created_at.is_empty()));

    let only_entries = adapter
        .find_all_for_pdf(&MovementsPdfQuery {
            warehouse_ids: vec![warehouse_id],
            product_id: None,
            category_ids: Vec::new(),
            movement_types: vec![MovementType::Entry],
            date_from: None,
            date_to: None,
        })
        .await
        .expect("entries");
    assert_eq!(only_entries.len(), 1);
    assert_eq!(only_entries[0].movement_type, "ENTRY");

    let entry_or_adjustment = adapter
        .find_all_for_pdf(&MovementsPdfQuery {
            warehouse_ids: vec![warehouse_id],
            product_id: None,
            category_ids: Vec::new(),
            movement_types: vec![MovementType::Entry, MovementType::Adjustment],
            date_from: None,
            date_to: None,
        })
        .await
        .expect("entry or adjustment");
    assert_eq!(entry_or_adjustment.len(), 2);

    let none = adapter
        .find_all_for_pdf(&MovementsPdfQuery {
            warehouse_ids: vec![warehouse_id],
            product_id: None,
            category_ids: Vec::new(),
            movement_types: Vec::new(),
            date_from: Some("2100-01-01".into()),
            date_to: None,
        })
        .await
        .expect("no match");
    assert!(none.is_empty());
}
