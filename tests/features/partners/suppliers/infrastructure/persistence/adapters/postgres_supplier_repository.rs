use app::features::partners::suppliers::domain::entity::supplier::Supplier;
use app::features::partners::suppliers::domain::repository::supplier_repository::{
    SupplierFilters, SupplierRepository,
};
use app::features::partners::suppliers::infrastructure::persistence::adapters::postgres_supplier_repository::PostgresSupplierRepository;
use laravel::db;
use laravel::testing::prelude::*;
use uuid::Uuid;

#[laravel::test]
async fn saves_reads_and_updates_supplier_with_children(_app: Application) {
    let repo = PostgresSupplierRepository::new();
    let code = repo.next_code().await.expect("code");
    let mut supplier =
        Supplier::create(code, "Adapter Supplier", "JURIDICO", "J-12345678-9", "Adapter").expect("supplier");
    supplier.add_email("a@b.com").expect("email");
    supplier.add_phone("123").expect("phone");
    supplier.add_address("Street 1", true, true).expect("address");
    supplier.add_address("Street 2", false, true).expect("address");

    let saved = repo.save(&supplier).await.expect("saved");
    assert_eq!(saved.id, supplier.id);
    assert_eq!(saved.emails.len(), 1);
    assert_eq!(saved.phones.len(), 1);
    assert_eq!(saved.addresses.len(), 2);
    assert!(repo.exists_by_id(supplier.id).await.expect("exists"));

    supplier.clear_emails();
    supplier.clear_phones();
    supplier.clear_addresses();
    supplier.add_email("updated@b.com").expect("email");
    supplier.add_address("Only Street", true, true).expect("address");
    supplier.update_legal_name("Updated Supplier").expect("name");
    let updated = repo.save(&supplier).await.expect("updated");
    assert_eq!(updated.legal_name, "Updated Supplier");
    assert_eq!(updated.emails.len(), 1);
    assert_eq!(updated.emails[0].email, "updated@b.com");
    assert!(updated.phones.is_empty());
    assert_eq!(updated.addresses.len(), 1);

    let found = repo.find_by_id(supplier.id).await.expect("query").expect("found");
    assert_eq!(found.id, supplier.id);
    assert_eq!(found.legal_name, "Updated Supplier");
}

#[laravel::test]
async fn lists_filters_and_orders_suppliers(_app: Application) {
    let repo = PostgresSupplierRepository::new();
    let prefix = format!("Filter{}", Uuid::new_v4().simple());
    let mut inactive =
        Supplier::create(1, &format!("{prefix} Inactive"), "NATURAL", "V-12345678-9", "Inactive").expect("supplier");
    inactive.deactivate();
    let active =
        Supplier::create(2, &format!("{prefix} Active"), "JURIDICO", "J-12345678-9", "Active").expect("supplier");
    repo.save(&inactive).await.expect("saved");
    repo.save(&active).await.expect("saved");

    let filters = SupplierFilters {
        search: Some(prefix.clone()),
        kind: None,
        active: Some(true),
    };
    let (rows, total) = repo.list(&filters, 0, 10, "s.legal_name ASC").await.expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, active.id);

    let all_filters = SupplierFilters {
        search: Some(prefix.clone()),
        ..SupplierFilters::default()
    };
    let (rows, total) = repo.list(&all_filters, 0, 1, "s.code DESC").await.expect("list");
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 1);
    let (rows, total) = repo.list(&all_filters, 0, 10, "s.legal_name ASC").await.expect("list");
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 2);
    assert!(rows[0].legal_name.ends_with("Active"));
}

#[laravel::test]
async fn detects_purchases_and_deletes_supplier(_app: Application) {
    let repo = PostgresSupplierRepository::new();
    let code = repo.next_code().await.expect("code");
    let supplier =
        Supplier::create(code, "Purchase Supplier", "JURIDICO", "J-12345678-9", "Purchase").expect("supplier");
    repo.save(&supplier).await.expect("saved");
    assert!(!repo.has_purchases(supplier.id).await.expect("query"));
    assert!(repo.ids_with_purchases(&[supplier.id]).await.expect("query").is_empty());

    let purchase_id = Uuid::new_v4();
    let number = format!("PUR-{}", &Uuid::new_v4().simple().to_string()[..8]);
    let supplier_id = supplier.id;
    db::query!(
        "INSERT INTO purchases (id, purchase_number, supplier_id, issue_date, due_date, created_at, updated_at) \
         VALUES ({purchase_id}, {number}, {supplier_id}, CURRENT_DATE, CURRENT_DATE, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("purchase");

    assert!(repo.has_purchases(supplier.id).await.expect("query"));
    let ids = repo.ids_with_purchases(&[supplier.id]).await.expect("query");
    assert!(ids.contains(&supplier.id));

    db::query!("DELETE FROM purchases WHERE id = {purchase_id}")
        .delete()
        .await
        .expect("delete purchase");
    repo.delete(supplier.id).await.expect("delete");
    assert!(repo.find_by_id(supplier.id).await.expect("query").is_none());
}

#[laravel::test]
async fn next_code_increments(_app: Application) {
    let repo = PostgresSupplierRepository::new();
    let before = repo.next_code().await.expect("next");
    assert!(before >= 1);
    let supplier = Supplier::create(before, "Next Supplier", "JURIDICO", "J-12345678-9", "Next").expect("supplier");
    repo.save(&supplier).await.expect("saved");
    assert_eq!(repo.next_code().await.expect("next"), before + 1);
}
