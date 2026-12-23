use app::features::partners::customers::profile::domain::entity::customer::Customer;
use app::features::partners::customers::profile::domain::entity::customer_address::CustomerAddress;
use app::features::partners::customers::profile::domain::entity::customer_email::CustomerEmail;
use app::features::partners::customers::profile::domain::entity::customer_phone::CustomerPhone;
use app::features::partners::customers::profile::domain::repository::customer_repository::{
    CustomerFilters, CustomerRepository,
};
use app::features::partners::customers::profile::infrastructure::persistence::adapters::postgres_customer_repository::PostgresCustomerRepository;
use laravel::db;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::admin_id;

fn unique_rif() -> String {
    let n = (Uuid::new_v4().as_u128() % 100_000_000) as u32;
    format!("J-{n:08}-{}", n % 10)
}

#[laravel::test]
async fn saves_reads_and_updates_customer_with_children(_app: Application) {
    let repo = PostgresCustomerRepository::new();
    let mut customer = Customer::create(
        1,
        "Adapter Corp",
        "BUSINESS",
        &unique_rif(),
        "Adapter",
        15,
        Decimal::from(50i64),
    )
    .expect("customer");
    customer.update_notes(Some("Test notes".into()));
    customer.add_email("a@b.com").expect("email");
    customer.add_phone("123").expect("phone");
    customer.add_address("Street 1", true, true).expect("address");
    customer.add_address("Street 2", false, true).expect("address");

    let saved = repo.save(&customer).await.expect("saved");
    assert_eq!(saved.id, customer.id);
    assert_eq!(saved.emails.len(), 1);
    assert_eq!(saved.phones.len(), 1);
    assert_eq!(saved.addresses.len(), 2);
    assert!(repo.exists_by_id(customer.id).await.expect("exists"));
    assert!(repo.exists_by_rif(&customer.rif).await.expect("rif"));
    assert!(
        !repo
            .exists_by_rif_excluding(&customer.rif, customer.id)
            .await
            .expect("rif")
    );

    customer.clear_emails();
    customer.clear_phones();
    customer.clear_addresses();
    customer.add_email("updated@b.com").expect("email");
    customer.add_address("Only Street", true, true).expect("address");
    customer.update_legal_name("Updated Corp").expect("name");
    let updated = repo.save(&customer).await.expect("updated");
    assert_eq!(updated.legal_name, "Updated Corp");
    assert_eq!(updated.emails.len(), 1);
    assert_eq!(updated.emails[0].email, "updated@b.com");
    assert!(updated.phones.is_empty());
    assert_eq!(updated.addresses.len(), 1);

    let found = repo.find_by_id(customer.id).await.expect("query").expect("found");
    assert_eq!(found.id, customer.id);
    assert_eq!(found.legal_name, "Updated Corp");
}

#[laravel::test]
async fn lists_filters_and_orders_customers(_app: Application) {
    let repo = PostgresCustomerRepository::new();
    let prefix = format!("Filter{}", Uuid::new_v4().simple());
    let mut inactive = Customer::create(
        1,
        &format!("{prefix} Inactive"),
        "INDIVIDUAL",
        &unique_rif(),
        "Inactive",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    inactive.update_notes(Some("Test notes".into()));
    inactive.deactivate();
    let mut active = Customer::create(
        2,
        &format!("{prefix} Active"),
        "BUSINESS",
        &unique_rif(),
        "Active",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    active.update_notes(Some("Test notes".into()));
    repo.save(&inactive).await.expect("saved");
    repo.save(&active).await.expect("saved");

    let filters = CustomerFilters {
        search: Some(prefix.clone()),
        kind: None,
        active: Some(true),
        ..CustomerFilters::default()
    };
    let (rows, total) = repo.list(&filters, 0, 10, "c.legal_name ASC").await.expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, active.id);

    let all_filters = CustomerFilters {
        search: Some(prefix.clone()),
        ..CustomerFilters::default()
    };
    let (rows, total) = repo.list(&all_filters, 0, 1, "c.code DESC").await.expect("list");
    assert_eq!(total, 2);
    assert_eq!(rows.len(), 1);

    let (next, _) = repo.list(&all_filters, 0, 10, "c.legal_name ASC").await.expect("list");
    assert_eq!(next.len(), 2);
    assert!(next[0].legal_name.ends_with("Active"));
}

#[laravel::test]
async fn searches_customers_by_alias(_app: Application) {
    let repo = PostgresCustomerRepository::new();
    let token = format!("Alias{}", Uuid::new_v4().simple());
    let mut customer = Customer::create(
        1,
        "Alias Search Corp",
        "BUSINESS",
        &unique_rif(),
        &format!("{token} Match"),
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    customer.update_notes(Some("Test notes".into()));
    repo.save(&customer).await.expect("saved");

    let filters = CustomerFilters {
        search: Some(token),
        ..CustomerFilters::default()
    };
    let (rows, total) = repo.list(&filters, 0, 10, "c.legal_name ASC").await.expect("list");
    assert_eq!(total, 1);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].id, customer.id);
}

#[laravel::test]
async fn tracks_associated_records_and_deletes_customer(_app: Application) {
    let repo = PostgresCustomerRepository::new();
    let mut customer = Customer::create(
        1,
        "Assoc Corp",
        "BUSINESS",
        &unique_rif(),
        "Assoc",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    customer.update_notes(Some("Test notes".into()));
    repo.save(&customer).await.expect("saved");
    assert!(!repo.has_associated_records(customer.id).await.expect("query"));
    assert!(
        repo.ids_with_associated_records(&[customer.id])
            .await
            .expect("query")
            .is_empty()
    );

    let warehouse_id = Uuid::new_v4();
    let code = format!("W-{}", Uuid::new_v4().simple());
    db::query!("INSERT INTO warehouses (id, code, name, address) VALUES ({warehouse_id}, {code}, 'Main', 'Street')")
        .insert()
        .await
        .expect("warehouse");
    let access_id = Uuid::new_v4();
    let customer_id = customer.id;
    let granted_by = admin_id();
    db::query!("INSERT INTO customer_warehouse_access (id, customer_id, warehouse_id, granted_by) VALUES ({access_id}, {customer_id}, {warehouse_id}, {granted_by})")
        .insert()
        .await
        .expect("access");

    assert!(repo.has_associated_records(customer.id).await.expect("query"));
    let ids = repo.ids_with_associated_records(&[customer.id]).await.expect("query");
    assert!(ids.contains(&customer.id));

    db::query!("DELETE FROM customer_warehouse_access WHERE id = {access_id}")
        .delete()
        .await
        .expect("delete access");
    repo.delete(customer.id).await.expect("delete");
    assert!(repo.find_by_id(customer.id).await.expect("query").is_none());
}

#[laravel::test]
async fn next_code_increments(_app: Application) {
    let repo = PostgresCustomerRepository::new();
    let before = repo.next_code().await.expect("next");
    assert!(before >= 1);
    let mut customer = Customer::create(
        before,
        "Next Code Corp",
        "BUSINESS",
        &unique_rif(),
        "Next",
        0,
        Decimal::from(0i64),
    )
    .expect("customer");
    customer.update_notes(Some("Test notes".into()));
    repo.save(&customer).await.expect("saved");
    assert_eq!(repo.next_code().await.expect("next"), before + 1);
}
