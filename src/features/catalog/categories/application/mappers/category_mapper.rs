use crate::features::catalog::categories::application::dto::response::{CategoryDetailResponse, CategoryListResponse};
use crate::features::catalog::categories::domain::entity::Category;

pub struct CategoryMapper;

impl CategoryMapper {
    pub fn to_detail_response(category: &Category, product_count: i64) -> CategoryDetailResponse {
        CategoryDetailResponse {
            id: category.id(),
            name: category.name().to_owned(),
            description: category.description().map(str::to_owned),
            active: category.active(),
            product_count,
            created_at: category.created_at().to_owned(),
            updated_at: category.updated_at().to_owned(),
        }
    }

    pub fn to_list_response(category: &Category, deletable: bool) -> CategoryListResponse {
        CategoryListResponse {
            id: category.id(),
            name: category.name().to_owned(),
            description: category.description().map(str::to_owned),
            active: category.active(),
            deletable,
        }
    }
}
