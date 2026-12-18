use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Warehouse ",
            "inventory.warehouses.management.errors.theWarehouseCannotBeDeletedBecauseItHasAssociatedRecords",
        ),
        (
            "Warehouse code cannot be blank",
            "inventory.warehouses.management.errors.warehouseCodeCannotBeBlank",
        ),
        (
            "Warehouse code cannot exceed 50 characters",
            "inventory.warehouses.management.errors.warehouseCodeCannotExceed50Characters",
        ),
        (
            "Warehouse name cannot be blank",
            "inventory.warehouses.management.errors.warehouseNameCannotBeBlank",
        ),
        (
            "Warehouse name cannot exceed 100 characters",
            "inventory.warehouses.management.errors.warehouseNameCannotExceed100Characters",
        ),
    ],
    prefixes: &[
        (
            "Warehouse is not active: ",
            "inventory.warehouses.management.errors.theWarehouseIsNotActive",
        ),
        (
            "Warehouse with code already exists: ",
            "inventory.warehouses.management.errors.aWarehouseWithThisCodeAlreadyExists",
        ),
        (
            "Warehouse not found with id: ",
            "inventory.warehouses.management.errors.warehouseNotFound",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
