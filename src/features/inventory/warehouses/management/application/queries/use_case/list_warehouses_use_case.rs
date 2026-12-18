use crate::features::inventory::warehouses::management::application::dto::response::WarehouseMapper;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_list_response::WarehouseListResponse;
use crate::features::inventory::warehouses::management::application::dto::response::warehouse_option_response::WarehouseOptionResponse;
use crate::features::inventory::warehouses::management::application::exceptions::WarehouseError;
use crate::features::inventory::warehouses::management::domain::repository::warehouse_repository::WarehouseRepository;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListWarehousesQuery {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct WarehouseOptionsQuery {
    pub active: Option<bool>,
}

pub struct ListWarehousesUseCase<R: WarehouseRepository> {
    repository: R,
}

impl<R: WarehouseRepository> ListWarehousesUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        query: ListWarehousesQuery,
    ) -> Result<PageResponse<WarehouseListResponse>, WarehouseError> {
        let search = query
            .search
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(20);
        let size = if size <= 0 { 20 } else { size.min(1000) };
        let delete_only = query.action.as_deref() == Some("DELETE");
        let order = order_fragment(query.order_by.as_deref(), query.order_dir.as_deref());
        let (rows, total) = self
            .repository
            .list(search.as_deref(), query.active, delete_only, page, size, order)
            .await?;
        let content = rows
            .iter()
            .map(|(warehouse, deletable)| WarehouseMapper::to_list(warehouse, *deletable))
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }

    pub async fn execute_options(&self, active: Option<bool>) -> Result<Vec<WarehouseOptionResponse>, WarehouseError> {
        let rows = self.repository.options(active).await?;
        Ok(rows
            .into_iter()
            .map(|(id, name)| WarehouseMapper::to_option(id, &name))
            .collect())
    }
}

fn order_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> &'static str {
    let descending = order_dir.is_some_and(|dir| dir.eq_ignore_ascii_case("desc"));
    match (order_by.unwrap_or("name"), descending) {
        ("code", false) => "w.code ASC",
        ("code", true) => "w.code DESC",
        ("createdAt", false) => "w.created_at ASC",
        ("createdAt", true) => "w.created_at DESC",
        (_, false) => "w.name ASC",
        (_, true) => "w.name DESC",
    }
}
