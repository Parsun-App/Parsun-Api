use uuid::Uuid;

use super::invoice_line_allocation::InvoiceLineAllocation;

#[derive(Debug, Clone, PartialEq)]
pub struct InvoiceWarehouseStock {
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    pub warehouse_name: String,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InvoiceLine {
    id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    quantity: f64,
    returned_quantity: f64,
    unit_price: f64,
    line_total: f64,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    base_quantity: f64,
    allocations: Vec<InvoiceLineAllocation>,
    warehouse_stocks: Vec<InvoiceWarehouseStock>,
}

impl InvoiceLine {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        product_id: Uuid,
        product_name: String,
        product_code: String,
        quantity: f64,
        unit_price: f64,
        allocations: Vec<InvoiceLineAllocation>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            product_id,
            product_name,
            product_code,
            quantity,
            returned_quantity: 0.0,
            unit_price,
            line_total: quantity * unit_price,
            sell_by_lot: false,
            lot_type: None,
            units_per_lot: None,
            base_quantity: quantity,
            allocations,
            warehouse_stocks: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        product_id: Uuid,
        product_name: String,
        product_code: String,
        quantity: f64,
        returned_quantity: f64,
        unit_price: f64,
        line_total: f64,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        base_quantity: f64,
        allocations: Vec<InvoiceLineAllocation>,
    ) -> Self {
        Self {
            id,
            product_id,
            product_name,
            product_code,
            quantity,
            returned_quantity,
            unit_price,
            line_total,
            sell_by_lot,
            lot_type,
            units_per_lot,
            base_quantity,
            allocations,
            warehouse_stocks: Vec::new(),
        }
    }

    pub fn apply_lot(
        &mut self,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        base_quantity: f64,
    ) {
        self.sell_by_lot = sell_by_lot;
        self.lot_type = if sell_by_lot { lot_type } else { None };
        self.units_per_lot = if sell_by_lot { units_per_lot } else { None };
        self.base_quantity = if sell_by_lot { base_quantity } else { self.quantity };
    }

    pub fn set_warehouse_stocks(&mut self, stocks: Vec<InvoiceWarehouseStock>) {
        self.warehouse_stocks = stocks;
    }

    pub fn id(&self) -> Uuid {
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
    pub fn returned_quantity(&self) -> f64 {
        self.returned_quantity
    }
    pub fn unit_price(&self) -> f64 {
        self.unit_price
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
    pub fn allocations(&self) -> &[InvoiceLineAllocation] {
        &self.allocations
    }
    pub fn warehouse_stocks(&self) -> &[InvoiceWarehouseStock] {
        &self.warehouse_stocks
    }
}
