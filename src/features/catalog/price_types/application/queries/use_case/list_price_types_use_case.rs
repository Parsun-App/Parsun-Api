use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::application::exceptions::PriceTypeError;
use crate::features::catalog::price_types::application::mappers::PriceTypeMapper;
use crate::features::catalog::price_types::domain::repository::PriceTypeRepository;
use crate::shared::dto::PageResponse;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListPriceTypesQuery {
    pub search: Option<String>,
    pub active: Option<bool>,
    pub page: Option<i64>,
    pub size: Option<i64>,
    pub order_by: Option<String>,
    pub order_dir: Option<String>,
    pub action: Option<String>,
}

pub struct ListPriceTypesUseCase<R: PriceTypeRepository> {
    repository: R,
}
impl<R: PriceTypeRepository> ListPriceTypesUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    pub async fn execute(&self, query: ListPriceTypesQuery) -> Result<PageResponse<PriceTypeResponse>, PriceTypeError> {
        let search = query.search.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
        let page = query.page.unwrap_or(0).max(0);
        let size = query.size.unwrap_or(10);
        let size = if size <= 0 { 10 } else { size.min(1000) };
        let delete_only = query.action.as_deref() == Some("DELETE");
        let order = order_fragment(query.order_by.as_deref(), query.order_dir.as_deref());
        let (rows, total) = self
            .repository
            .find_all_with_filters(search.as_deref(), query.active, delete_only, page, size, order)
            .await?;
        let content = rows
            .iter()
            .map(|(pt, deletable)| PriceTypeMapper::to_response(pt, *deletable))
            .collect();
        Ok(PageResponse::new(content, total, size, page))
    }
}

fn order_fragment(order_by: Option<&str>, order_dir: Option<&str>) -> &'static str {
    let descending = order_dir.is_some_and(|d| d.eq_ignore_ascii_case("desc"));
    match (order_by.unwrap_or("name"), descending) {
        ("createdAt", false) => "pt.created_at ASC",
        ("createdAt", true) => "pt.created_at DESC",
        ("updatedAt", false) => "pt.updated_at ASC",
        ("updatedAt", true) => "pt.updated_at DESC",
        (_, false) => "pt.name ASC",
        (_, true) => "pt.name DESC",
    }
}
