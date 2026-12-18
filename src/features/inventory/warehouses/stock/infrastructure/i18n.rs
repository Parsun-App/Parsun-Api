use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Amount to add must be positive",
            "inventory.warehouses.stock.errors.amountToAddMustBePositive",
        ),
        (
            "Amount to remove must be positive",
            "inventory.warehouses.stock.errors.amountToRemoveMustBePositive",
        ),
        (
            "Adjusted quantity cannot be negative",
            "inventory.warehouses.stock.errors.adjustedQuantityCannotBeNegative",
        ),
        (
            "Amount to reserve must be positive",
            "inventory.warehouses.stock.errors.amountToReserveMustBePositive",
        ),
        (
            "Amount to release must be positive",
            "inventory.warehouses.stock.errors.amountToReleaseMustBePositive",
        ),
        (
            "Amount to deduct must be positive",
            "inventory.warehouses.stock.errors.amountToDeductMustBePositive",
        ),
        (
            "Allocation quantity must be positive",
            "inventory.warehouses.stock.errors.allocationQuantityMustBePositive",
        ),
        (
            "Stock quantity must be positive",
            "inventory.warehouses.stock.errors.stockQuantityMustBePositive",
        ),
        (
            "Page must be zero or greater",
            "inventory.warehouses.stock.errors.pageMustBeZeroOrGreater",
        ),
    ],
    prefixes: &[
        (
            "Insufficient stock for product ",
            "inventory.warehouses.stock.errors.thereIsNotEnoughStockForTheProductInTheSelectedWarehouse",
        ),
        (
            "No stock found for product ",
            "inventory.warehouses.stock.errors.noStockWasFoundForTheProductInTheSelectedWarehouse",
        ),
        (
            "Stock not found for warehouse=",
            "inventory.warehouses.stock.errors.noStockWasFoundForTheSelectedWarehouseAndProduct",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
