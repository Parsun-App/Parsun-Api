use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::features::inventory::warehouses::stock::application::exceptions::StockError;
use app::features::inventory::warehouses::stock::application::ports::out::stock_catalog_gateway::{
    CatalogComponent, CatalogProduct, StockCatalogGateway,
};
use laravel::numeric::Decimal;
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct FakeStockCatalogGateway {
    products: Arc<Mutex<HashMap<Uuid, CatalogProduct>>>,
}

impl FakeStockCatalogGateway {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&self, product: CatalogProduct) {
        self.products.lock().expect("lock").insert(product.id, product);
    }

    pub fn add_simple(&self, id: Uuid, code: &str, name: &str) {
        self.add(CatalogProduct {
            id,
            code: code.to_owned(),
            name: name.to_owned(),
            composite: false,
            components: Vec::new(),
        });
    }

    pub fn add_composite(&self, id: Uuid, code: &str, name: &str, components: Vec<(Uuid, Decimal)>) {
        self.add(CatalogProduct {
            id,
            code: code.to_owned(),
            name: name.to_owned(),
            composite: true,
            components: components
                .into_iter()
                .map(|(product_id, quantity)| CatalogComponent { product_id, quantity })
                .collect(),
        });
    }

    pub fn remove(&self, id: Uuid) {
        self.products.lock().expect("lock").remove(&id);
    }
}

impl StockCatalogGateway for FakeStockCatalogGateway {
    async fn get_product(&self, product_id: Uuid) -> Result<CatalogProduct, StockError> {
        self.find_product(product_id)
            .await?
            .ok_or(StockError::ProductNotFound(product_id))
    }

    async fn find_product(&self, product_id: Uuid) -> Result<Option<CatalogProduct>, StockError> {
        Ok(self.products.lock().expect("lock").get(&product_id).cloned())
    }
}
