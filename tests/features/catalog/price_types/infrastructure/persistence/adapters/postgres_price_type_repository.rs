use app::features::catalog::price_types::domain::{entity::PriceType, repository::PriceTypeRepository};
use app::features::catalog::price_types::infrastructure::persistence::adapters::PostgresPriceTypeRepository;
use laravel::testing::prelude::*;

use crate::support::fixtures::unique_name;

#[laravel::test]
async fn saves_reads_and_deletes_price_type(_app: Application) {
    let repository = PostgresPriceTypeRepository::new();
    let name = unique_name("Adapter Price Type");
    let price_type = PriceType::create(&name, Some("Original")).expect("price type");

    let saved = repository.save(&price_type).await.expect("saved");
    assert_eq!(saved.id(), price_type.id());

    let found = repository
        .find_by_id(price_type.id())
        .await
        .expect("query")
        .expect("persisted");
    assert_eq!(found.name(), name);
    assert!(repository.exists_by_name(&name).await.expect("query"));
    assert!(!repository.is_in_use(price_type.id()).await.expect("query"));

    repository.delete(price_type.id()).await.expect("deleted");
    let missing = repository.find_by_id(price_type.id()).await.expect("query");
    assert!(missing.is_none());
}

#[laravel::test]
async fn filters_price_types_by_search_with_pagination(_app: Application) {
    let repository = PostgresPriceTypeRepository::new();
    let prefix = unique_name("Filter Price Adapter");
    for suffix in ["One", "Two", "Three"] {
        let price_type = PriceType::create(&format!("{prefix} {suffix}"), None).expect("price type");
        repository.save(&price_type).await.expect("saved");
    }

    let (rows, total) = repository
        .find_all_with_filters(Some(&prefix), Some(true), false, 0, 2, "pt.name ASC")
        .await
        .expect("list");

    assert_eq!(total, 3);
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|(price_type, deletable)| price_type.name().starts_with(&prefix) && *deletable)
    );
}
