use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::inventory::warehouses::stock::domain::valueobjects::movement_type::MovementType;
use crate::features::inventory::warehouses::stock::domain::valueobjects::reference_type::ReferenceType;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StockMovement {
    id: Uuid,
    warehouse_id: Uuid,
    product_id: Uuid,
    movement_type: MovementType,
    quantity: Decimal,
    previous_stock: Decimal,
    new_stock: Decimal,
    origin_movement_id: Option<Uuid>,
    transfer_batch_id: Option<String>,
    reference_type: Option<ReferenceType>,
    reference_id: Option<Uuid>,
    reference_number: Option<String>,
    notes: Option<String>,
    created_at: String,
}

impl StockMovement {
    #[allow(clippy::too_many_arguments)]
    pub fn create(
        warehouse_id: Uuid,
        product_id: Uuid,
        movement_type: MovementType,
        quantity: Decimal,
        previous_stock: Decimal,
        new_stock: Decimal,
        origin_movement_id: Option<Uuid>,
        transfer_batch_id: Option<String>,
        notes: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            warehouse_id,
            product_id,
            movement_type,
            quantity,
            previous_stock,
            new_stock,
            origin_movement_id,
            transfer_batch_id,
            reference_type: None,
            reference_id: None,
            reference_number: None,
            notes,
            created_at: String::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn create_with_reference(
        warehouse_id: Uuid,
        product_id: Uuid,
        movement_type: MovementType,
        quantity: Decimal,
        previous_stock: Decimal,
        new_stock: Decimal,
        origin_movement_id: Option<Uuid>,
        transfer_batch_id: Option<String>,
        reference_type: Option<ReferenceType>,
        reference_id: Option<Uuid>,
        reference_number: Option<String>,
        notes: Option<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            warehouse_id,
            product_id,
            movement_type,
            quantity,
            previous_stock,
            new_stock,
            origin_movement_id,
            transfer_batch_id,
            reference_type,
            reference_id,
            reference_number,
            notes,
            created_at: String::new(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reconstitute(
        id: Uuid,
        warehouse_id: Uuid,
        product_id: Uuid,
        movement_type: MovementType,
        quantity: Decimal,
        previous_stock: Decimal,
        new_stock: Decimal,
        origin_movement_id: Option<Uuid>,
        transfer_batch_id: Option<String>,
        reference_type: Option<ReferenceType>,
        reference_id: Option<Uuid>,
        reference_number: Option<String>,
        notes: Option<String>,
        created_at: String,
    ) -> Self {
        Self {
            id,
            warehouse_id,
            product_id,
            movement_type,
            quantity,
            previous_stock,
            new_stock,
            origin_movement_id,
            transfer_batch_id,
            reference_type,
            reference_id,
            reference_number,
            notes,
            created_at,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }
    pub fn warehouse_id(&self) -> Uuid {
        self.warehouse_id
    }
    pub fn product_id(&self) -> Uuid {
        self.product_id
    }
    pub fn movement_type(&self) -> MovementType {
        self.movement_type
    }
    pub fn quantity(&self) -> Decimal {
        self.quantity.clone()
    }
    pub fn previous_stock(&self) -> Decimal {
        self.previous_stock.clone()
    }
    pub fn new_stock(&self) -> Decimal {
        self.new_stock.clone()
    }
    pub fn origin_movement_id(&self) -> Option<Uuid> {
        self.origin_movement_id
    }
    pub fn transfer_batch_id(&self) -> Option<&str> {
        self.transfer_batch_id.as_deref()
    }
    pub fn reference_type(&self) -> Option<ReferenceType> {
        self.reference_type
    }
    pub fn reference_id(&self) -> Option<Uuid> {
        self.reference_id
    }
    pub fn reference_number(&self) -> Option<&str> {
        self.reference_number.as_deref()
    }
    pub fn notes(&self) -> Option<&str> {
        self.notes.as_deref()
    }
    pub fn created_at(&self) -> &str {
        &self.created_at
    }
}
