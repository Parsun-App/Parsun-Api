use uuid::Uuid;

use crate::features::procurement::purchases::domain::entity::purchase_line_allocation::PurchaseLineAllocation;
use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::domain::valueobjects::purchase_line_id::PurchaseLineId;

#[derive(Debug, Clone)]
pub struct PurchaseLine {
    id: PurchaseLineId,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    quantity: f64,
    unit_cost: f64,
    line_total: f64,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    base_quantity: f64,
    allocations: Vec<PurchaseLineAllocation>,
}

impl PurchaseLine {
    pub fn create(
        product_id: Uuid,
        product_name: impl Into<String>,
        product_code: impl Into<String>,
        quantity: f64,
        unit_cost: f64,
        allocations: Vec<PurchaseLineAllocation>,
    ) -> Result<Self, PurchaseError> {
        if quantity <= 0.0 {
            return Err(PurchaseError::Validation(
                "Quantity must be greater than zero".into(),
            ));
        }
        if unit_cost < 0.0 {
            return Err(PurchaseError::Validation(
                "Unit cost must be greater than or equal to zero".into(),
            ));
        }
        Ok(Self {
            id: PurchaseLineId::generate(),
            product_id,
            product_name: product_name.into(),
            product_code: product_code.into(),
            quantity,
            unit_cost,
            line_total: quantity * unit_cost,
            sell_by_lot: false,
            lot_type: None,
            units_per_lot: None,
            base_quantity: quantity,
            allocations,
        })
    }

    pub fn reconstitute(
        id: PurchaseLineId,
        product_id: Uuid,
        product_name: String,
        product_code: String,
        quantity: f64,
        unit_cost: f64,
        line_total: f64,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        base_quantity: f64,
        allocations: Vec<PurchaseLineAllocation>,
    ) -> Self {
        Self {
            id,
            product_id,
            product_name,
            product_code,
            quantity,
            unit_cost,
            line_total,
            sell_by_lot,
            lot_type,
            units_per_lot,
            base_quantity,
            allocations,
        }
    }

    pub fn apply_lot(
        &mut self,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        base_quantity: Option<f64>,
    ) {
        self.sell_by_lot = sell_by_lot;
        self.lot_type = if sell_by_lot { lot_type } else { None };
        self.units_per_lot = if sell_by_lot { units_per_lot } else { None };
        self.base_quantity = if sell_by_lot {
            base_quantity.unwrap_or(self.quantity)
        } else {
            self.quantity
        };
    }

    pub fn id(&self) -> PurchaseLineId {
        self.id
    }

    pub fn product_id(&self) -> Uuid {
        self.product_id
    }

    pub fn product_name(&self) -> &str {
        &self.product_name
    }

    pub fn product_code(&self) -> &str {
        &self.product_code
    }

    pub fn quantity(&self) -> f64 {
        self.quantity
    }

    pub fn unit_cost(&self) -> f64 {
        self.unit_cost
    }

    pub fn line_total(&self) -> f64 {
        self.line_total
    }

    pub fn sell_by_lot(&self) -> bool {
        self.sell_by_lot
    }

    pub fn lot_type(&self) -> Option<&str> {
        self.lot_type.as_deref()
    }

    pub fn units_per_lot(&self) -> Option<i32> {
        self.units_per_lot
    }

    pub fn base_quantity(&self) -> f64 {
        self.base_quantity
    }

    pub fn allocations(&self) -> &[PurchaseLineAllocation] {
        &self.allocations
    }
}
