use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use crate::features::catalog::products::application::create::request::CreateProductRequest;
use crate::features::catalog::products::application::dto::request::ProductPriceRequest;
use crate::features::catalog::products::application::dto::response::ProductDetailResponse;
use crate::features::catalog::products::application::mappers::ProductMapper;
use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::entity::product_component::ProductComponent;
use crate::features::catalog::products::domain::exceptions::ProductError;
use crate::features::catalog::products::domain::repository::ProductRepository;
use crate::features::catalog::products::domain::valueobjects::product_price::ProductPrice;

pub struct CreateProductUseCase<R: ProductRepository> {
    repository: R,
}

impl<R: ProductRepository> CreateProductUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        request: CreateProductRequest,
    ) -> Result<ProductDetailResponse, ProductError> {
        let category_id = request
            .category_id
            .ok_or_else(|| ProductError::Validation("Category ID is required".into()))?;
        let category_name = self.repository.require_category(category_id).await?;

        let code = match request.code.as_deref() {
            Some(code) if !code.trim().is_empty() => code.to_owned(),
            _ => self.repository.generate_next_code().await?,
        };

        let product_prices = self.build_product_prices(request.product_prices).await?;

        let base_unit = request
            .base_unit
            .as_deref()
            .map(|value| value.trim().to_uppercase())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "UNIT".to_owned());
        self.require_enabled_unit(&base_unit).await?;
        let sell_by_lot = request.sell_by_lot.unwrap_or(false);
        self.require_lot_support(sell_by_lot).await?;

        let composite = request.composite.unwrap_or(false);
        let mut product = Product::create(
            Some(&code),
            request.name.as_deref(),
            request.description.as_deref(),
            Some(category_id),
            composite,
            Some(&base_unit),
            sell_by_lot,
            request.lot_type.as_deref(),
            request.units_per_lot,
            request.purchase_price,
        )?;

        if self
            .repository
            .exists_by_code(product.code(), None)
            .await?
        {
            return Err(ProductError::DuplicateCode(product.code().to_owned()));
        }

        product.set_product_prices(product_prices);
        let mut saved = self.repository.insert(&product).await?;

        if composite {
            if let Some(components) = request.components {
                if !components.is_empty() {
                    let built = self.build_components(saved.id(), components).await?;
                    saved.set_components(built)?;
                    saved = self.repository.update(&saved).await?;
                }
            }
        }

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

    async fn require_enabled_unit(&self, base_unit: &str) -> Result<(), ProductError> {
        if !self.repository.company_units_enabled().await? && base_unit != "UNIT" {
            return Err(ProductError::Validation(
                "Units of measure are disabled for this company".into(),
            ));
        }
        if !self.repository.is_unit_enabled(base_unit).await? {
            return Err(ProductError::Validation(format!(
                "Unit of measure is not enabled for this company: {base_unit}"
            )));
        }
        Ok(())
    }

    async fn require_lot_support(&self, sell_by_lot: bool) -> Result<(), ProductError> {
        if sell_by_lot && !self.repository.company_sell_by_lot_enabled().await? {
            return Err(ProductError::Validation(
                "Selling by lot is disabled for this company".into(),
            ));
        }
        Ok(())
    }

    async fn build_product_prices(
        &self,
        requests: Option<Vec<ProductPriceRequest>>,
    ) -> Result<Vec<ProductPrice>, ProductError> {
        let Some(requests) = requests else {
            return Ok(Vec::new());
        };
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
        requests: Vec<crate::features::catalog::products::application::create::request::ComponentRequest>,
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
