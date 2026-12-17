use app::features::catalog::categories::domain::{entity::Category, repository::CategoryRepository};
use app::features::catalog::categories::infrastructure::persistence::adapters::PostgresCategoryRepository;
use laravel::testing::prelude::*;

use crate::support::fixtures::unique_name;

#[laravel::test]
async fn saves_reads_and_updates_category(_app: Application) {
    let repository = PostgresCategoryRepository::new();
    let name = unique_name("Adapter");
    let mut category = Category::create(&name, Some("Original")).expect("category");

    let saved = repository.save(&category).await.expect("saved");
    assert_eq!(saved.id(), category.id());

    let found = repository
        .find_by_id(category.id())
        .await
        .expect("query")
        .expect("persisted");
    assert_eq!(found.name(), name);
    assert!(repository.exists_by_name(&name).await.expect("query"));

    category
        .update(&unique_name("Adapter Updated"), Some("Changed"), Some(false))
        .expect("update");
    let updated = repository.save(&category).await.expect("updated");
    assert!(!updated.active());
    assert_eq!(updated.description(), Some("Changed"));
}

#[laravel::test]
async fn filters_categories_by_search_with_pagination(_app: Application) {
    let repository = PostgresCategoryRepository::new();
    let prefix = unique_name("Filter Adapter");
    for suffix in ["One", "Two", "Three"] {
        let category = Category::create(&format!("{prefix} {suffix}"), None).expect("category");
        repository.save(&category).await.expect("saved");
    }

    let (rows, total) = repository
        .find_all_with_filters(Some(&prefix), Some(true), false, 0, 2, "c.name ASC")
        .await
        .expect("list");

    assert_eq!(total, 3);
    assert_eq!(rows.len(), 2);
    assert!(
        rows.iter()
            .all(|(category, deletable)| category.name().starts_with(&prefix) && *deletable)
    );
}
