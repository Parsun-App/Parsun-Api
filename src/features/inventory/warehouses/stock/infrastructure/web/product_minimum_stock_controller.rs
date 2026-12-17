use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;

use crate::features::inventory::warehouses::stock::application::minimum::request::update_product_minimum_stock_request::UpdateProductMinimumStockRequest;
use crate::features::inventory::warehouses::stock::application::minimum::use_case::update_product_minimum_stock_use_case::UpdateProductMinimumStockUseCase;
use crate::features::inventory::warehouses::stock::infrastructure::persistence::adapters::postgres_warehouse_stock_repository::PostgresWarehouseStockRepository;
use crate::features::inventory::warehouses::stock::infrastructure::web::warehouse_stock_controller::{parse_uuid, to_http};
use crate::shared::infrastructure::security::JwtUser;

pub async fn update(
    Authenticated(_user): Authenticated<JwtUser>,
    Params(product_id): Params<String>,
    Json(request): Json<UpdateProductMinimumStockRequest>,
) -> laravel::Result<NoContent> {
    let product_id = parse_uuid(product_id, "product")?;
    let use_case = UpdateProductMinimumStockUseCase::new(PostgresWarehouseStockRepository::new());
    use_case.execute(product_id, request).await.map_err(to_http)?;
    Ok(NoContent)
}
