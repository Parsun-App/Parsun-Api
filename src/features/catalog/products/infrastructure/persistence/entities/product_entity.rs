use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::catalog::products::domain::entity::product::Product;
use crate::features::catalog::products::domain::entity::product_component::ProductComponent;
use crate::features::catalog::products::domain::valueobjects::product_price::ProductPrice;

#[derive(Debug, Clone)]
pub struct ProductEntity {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Uuid,
    pub composite: bool,
    pub base_unit: String,
    pub sell_by_lot: bool,
    pub lot_type: Option<String>,
    pub units_per_lot: Option<i32>,
    pub active: bool,
    pub photo: Option<String>,
    pub purchase_price: Option<Decimal>,
    pub created_at: String,
    pub updated_at: String,
}

impl ProductEntity {
    pub fn from_domain(product: &Product) -> Self {
        Self {
            id: product.id(),
            code: product.code().to_owned(),
            name: product.name().to_owned(),
            description: product.description().map(str::to_owned),
            category_id: product.category_id(),
            composite: product.composite(),
            base_unit: product.base_unit().to_owned(),
            sell_by_lot: product.sell_by_lot(),
            lot_type: product.lot_type().map(str::to_owned),
            units_per_lot: product.units_per_lot(),
            active: product.active(),
            photo: product.photo().map(str::to_owned),
            purchase_price: product.purchase_price().cloned(),
            created_at: product.created_at().to_owned(),
            updated_at: product.updated_at().to_owned(),
        }
    }

    pub fn to_domain(&self) -> Product {
        Product::reconstitute(
            self.id,
            self.code.clone(),
            self.name.clone(),
            self.description.clone(),
            self.category_id,
            self.composite,
            self.base_unit.clone(),
            self.sell_by_lot,
            self.lot_type.clone(),
            self.units_per_lot,
            self.active,
            self.photo.clone(),
            self.purchase_price.clone(),
            Vec::<ProductComponent>::new(),
            Vec::<ProductPrice>::new(),
            self.created_at.clone(),
            self.updated_at.clone(),
        )
    }
}
