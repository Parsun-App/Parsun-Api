use uuid::Uuid;

use super::order_line_allocation::OrderLineAllocation;

#[derive(Debug, Clone, PartialEq)]
pub struct WarehouseStockItem {
    pub warehouse_id: Uuid,
    pub warehouse_code: String,
    pub warehouse_name: String,
    pub quantity: f64,
    pub reserved: f64,
    pub available: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OrderLine {
    id: Uuid,
    product_id: Uuid,
    product_name: String,
    product_code: String,
    category_id: Option<Uuid>,
    quantity: f64,
    unit_price: f64,
    line_total: f64,
    sell_by_lot: bool,
    lot_type: Option<String>,
    units_per_lot: Option<i32>,
    base_quantity: f64,
    allocations: Vec<OrderLineAllocation>,
    warehouse_stocks: Vec<WarehouseStockItem>,
}

impl OrderLine {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        product_id: Uuid,
        product_name: String,
        product_code: String,
        category_id: Option<Uuid>,
        quantity: f64,
        unit_price: f64,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        base_quantity: f64,
        allocations: Vec<OrderLineAllocation>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            product_id,
            product_name,
            product_code,
            category_id,
            quantity,
            unit_price,
            line_total: quantity * unit_price,
            sell_by_lot,
            lot_type,
            units_per_lot,
            base_quantity,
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
        category_id: Option<Uuid>,
        quantity: f64,
        unit_price: f64,
        line_total: f64,
        sell_by_lot: bool,
        lot_type: Option<String>,
        units_per_lot: Option<i32>,
        base_quantity: f64,
        allocations: Vec<OrderLineAllocation>,
    ) -> Self {
        Self {
            id,
            product_id,
            product_name,
            product_code,
            category_id,
            quantity,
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

    pub fn set_warehouse_stocks(&mut self, stocks: Vec<WarehouseStockItem>) {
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
    pub fn category_id(&self) -> Option<Uuid> {
        self.category_id
    }
    pub fn quantity(&self) -> f64 {
        self.quantity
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
    pub fn allocations(&self) -> &[OrderLineAllocation] {
        &self.allocations
    }
    pub fn warehouse_stocks(&self) -> &[WarehouseStockItem] {
        &self.warehouse_stocks
    }
}
