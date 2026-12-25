use laravel::numeric::Decimal;

use crate::features::catalog::products::application::transactions::response::product_with_stock_response::ProductWithStockResponse;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::{ProductListFilters, ProductRepository};

pub struct GetProductByCodeUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> GetProductByCodeUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        code: &str,
        customer_id: Option<uuid::Uuid>,
    ) -> Result<ProductWithStockResponse, ProductError> {
        let code = code.trim();
        if code.is_empty() {
            return Err(ProductError::Validation("El código del producto es obligatorio".into()));
        }
        let (rows, _) = self
            .repository
            .list_with_filters(ProductListFilters {
                search: Some(code.to_owned()),
                category_id: None,
                active: Some(true),
                composite: None,
                low_stock_ids: None,
                page: 0,
                size: 50,
                order_by: "code".to_owned(),
                order_dir: "asc".to_owned(),
            })
            .await?;
        let row = rows
            .into_iter()
            .find(|row| row.product.code().eq_ignore_ascii_case(code))
            .ok_or_else(|| ProductError::Validation(format!("Producto no encontrado con código: {code}")))?;
        let price_type_id = match customer_id {
            Some(customer_id) => self.repository.find_customer_price_type(customer_id).await?,
            None => None,
        };
        let customer_price = price_type_id
            .and_then(|price_type_id| {
                row.product
                    .product_prices()
                    .iter()
                    .find(|price| price.price_type_id() == price_type_id)
                    .map(|price| price.price().clone())
            })
            .or_else(|| row.product.purchase_price().cloned());
        Ok(ProductWithStockResponse {
            id: row.product.id().to_string(),
            code: row.product.code().to_owned(),
            name: row.product.name().to_owned(),
            category_id: row.product.category_id().to_string(),
            category_name: row.category_name,
            composite: row.product.composite(),
            active: row.product.active(),
            photo: row.product.photo().map(str::to_owned),
            customer_price,
            total_stock: Decimal::from(0),
            base_unit: row.product.base_unit().to_owned(),
            sell_by_lot: row.product.sell_by_lot(),
            lot_type: row.product.lot_type().map(str::to_owned),
            units_per_lot: row.product.units_per_lot(),
            stock: Vec::new(),
        })
    }
}
