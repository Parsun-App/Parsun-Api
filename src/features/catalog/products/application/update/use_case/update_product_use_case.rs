use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::features::catalog::products::application::dto::request::ProductPriceRequest;
use crate::features::catalog::products::application::dto::response::ProductDetailResponse;
use crate::features::catalog::products::application::mappers::ProductMapper;
use crate::features::catalog::products::application::update::request::{
    ComponentRequest, UpdateProductRequest,
};
use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::entity::product_component::ProductComponent;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::domain::valueobjects::product_price::ProductPrice;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct UpdateProductUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> UpdateProductUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateProductRequest,
    ) -> Result<ProductDetailResponse, ProductError> {
        self.execute_with_actor(id, request, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: Uuid,
        request: UpdateProductRequest,
        actor_id: Option<Uuid>,
    ) -> Result<ProductDetailResponse, ProductError> {
        let mut product = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(ProductError::NotFound(id))?;
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle_if_changed(actor_id, product.active(), request.active)
                .await
                .map_err(|error| ProductError::Forbidden(error.to_string()))?;
        }

        let category_id = request
            .category_id
            .ok_or_else(|| ProductError::Validation("Category ID is required".into()))?;
        let category_name = self.repository.require_category(category_id).await?;

        product.update(
            request.name.as_deref(),
            request.description.as_deref(),
            Some(category_id),
            request.purchase_price,
            request.active,
        )?;

        if request.sell_by_lot.is_some()
            || request.lot_type.is_some()
            || request.units_per_lot.is_some()
        {
            if request.sell_by_lot.unwrap_or(false)
                && !self.repository.company_sell_by_lot_enabled().await?
            {
                return Err(ProductError::Validation(
                    "Selling by lot is disabled for this company".into(),
                ));
            }
            product.update_lot(
                request.sell_by_lot,
                request.lot_type.as_deref(),
                request.units_per_lot,
            )?;
        }

        if request.composite == Some(true) && !product.composite() {
            product.make_composite();
        }

        if product.composite() {
            if let Some(components) = request.components {
                let built = self.build_components(id, components).await?;
                product.set_components(built)?;
            }
        }

        if let Some(prices) = request.product_prices {
            let built = self.build_product_prices(prices).await?;
            product.set_product_prices(built);
        }

        let saved = self.repository.update(&product).await?;
        let component_products = self.load_component_products(&saved).await?;
        let price_type_names = self.resolve_price_type_names(&saved).await?;
        Ok(ProductMapper::to_detail_response(
            &saved,
            &category_name,
            &component_products,
            &price_type_names,
            true,
        ))
    }

    async fn build_product_prices(
        &self,
        requests: Vec<ProductPriceRequest>,
    ) -> Result<Vec<ProductPrice>, ProductError> {
        let mut prices = Vec::new();
        for request in requests {
            let price_type_id = request
                .price_type_id
                .ok_or_else(|| ProductError::Validation("Price type ID is required".into()))?;
            self.repository.require_price_type(price_type_id).await?;
            prices.push(ProductPrice::create(
                Some(price_type_id),
                request.price,
                request.profit_margin,
            )?);
        }
        Ok(prices)
    }

    async fn build_components(
        &self,
        parent_id: Uuid,
        requests: Vec<ComponentRequest>,
    ) -> Result<Vec<ProductComponent>, ProductError> {
        let mut seen = HashSet::new();
        let mut components = Vec::new();
        for request in requests {
            let component_product_id = request
                .component_product_id
                .ok_or_else(|| ProductError::Validation("Component product ID is required".into()))?;
            if !seen.insert(component_product_id) {
                return Err(ProductError::DuplicateComponent(component_product_id));
            }
            let target = self
                .repository
                .find_by_id(component_product_id)
                .await?
                .ok_or(ProductError::NotFound(component_product_id))?;
            if target.composite() {
                return Err(ProductError::CompositeCannotBeComponent(component_product_id));
            }
            components.push(ProductComponent::new(
                Uuid::new_v4(),
                parent_id,
                Some(component_product_id),
                request.quantity,
            )?);
        }
        Ok(components)
    }

    async fn load_component_products(
        &self,
        product: &Product,
    ) -> Result<HashMap<Uuid, Product>, ProductError> {
        let mut map = HashMap::new();
        for component in product.components() {
            if let Some(target) = self
                .repository
                .find_by_id(component.component_product_id())
                .await?
            {
                map.insert(target.id(), target);
            }
        }
        Ok(map)
    }

    async fn resolve_price_type_names(
        &self,
        product: &Product,
    ) -> Result<HashMap<Uuid, String>, ProductError> {
        let mut names = HashMap::new();
        for price in product.product_prices() {
            let name = self
                .repository
                .price_type_name(price.price_type_id())
                .await?
                .unwrap_or_default();
            names.insert(price.price_type_id(), name);
        }
        Ok(names)
    }
}
