use std::collections::HashMap;

use uuid::Uuid;

use crate::features::catalog::products::application::dto::response::{
    ComponentResponse, ProductDetailResponse, ProductListResponse, ProductPriceDetailResponse,
    ProductPriceListItem,
};
use crate::features::catalog::products::domain::entity::product::Product;

pub struct ProductMapper;

impl ProductMapper {
    pub fn to_list_response(
        product: &Product,
        category_name: &str,
        deletable: bool,
        low_stock: bool,
    ) -> ProductListResponse {
        let prices = product
            .product_prices()
            .iter()
            .map(|price| ProductPriceListItem {
                price_type_id: price.price_type_id().to_string(),
                price: price.price().clone(),
            })
            .collect();
        ProductListResponse {
            id: product.id().to_string(),
            code: product.code().to_owned(),
            name: product.name().to_owned(),
            category_id: product.category_id().to_string(),
            category_name: category_name.to_owned(),
            composite: product.composite(),
            active: product.active(),
            purchase_price: product.purchase_price().cloned(),
            base_unit: product.base_unit().to_owned(),
            sell_by_lot: product.sell_by_lot(),
            lot_type: product.lot_type().map(str::to_owned),
            units_per_lot: product.units_per_lot(),
            product_prices: prices,
            deletable,
            low_stock,
        }
    }

    pub fn to_detail_response(
        product: &Product,
        category_name: &str,
        component_products: &HashMap<Uuid, Product>,
        price_type_names: &HashMap<Uuid, String>,
        deletable: bool,
    ) -> ProductDetailResponse {
        let components = product
            .components()
            .iter()
            .map(|component| {
                let target = component_products.get(&component.component_product_id());
                ComponentResponse {
                    id: component.id().to_string(),
                    component_product_id: component.component_product_id().to_string(),
                    component_product_code: target
                        .map(|product| product.code().to_owned())
                        .unwrap_or_default(),
                    component_product_name: target
                        .map(|product| product.name().to_owned())
                        .unwrap_or_default(),
                    quantity: component.quantity().clone(),
                }
            })
            .collect();

        let prices = product
            .product_prices()
            .iter()
            .map(|price| ProductPriceDetailResponse {
                id: price.id().map(|id| id.to_string()).unwrap_or_default(),
                price_type_id: price.price_type_id().to_string(),
                price_type_name: price_type_names
                    .get(&price.price_type_id())
                    .cloned()
                    .unwrap_or_default(),
                price: price.price().clone(),
                profit_margin: price.profit_margin().cloned(),
            })
            .collect();

        ProductDetailResponse {
            id: product.id().to_string(),
            code: product.code().to_owned(),
            name: product.name().to_owned(),
            description: product.description().map(str::to_owned),
            category_id: product.category_id().to_string(),
            category_name: category_name.to_owned(),
            composite: product.composite(),
            active: product.active(),
            deletable,
            photo: product.photo().map(str::to_owned),
            purchase_price: product.purchase_price().cloned(),
            base_unit: product.base_unit().to_owned(),
            sell_by_lot: product.sell_by_lot(),
            lot_type: product.lot_type().map(str::to_owned),
            units_per_lot: product.units_per_lot(),
            components,
            product_prices: prices,
            created_at: product.created_at().to_owned(),
            updated_at: product.updated_at().to_owned(),
        }
    }
}
