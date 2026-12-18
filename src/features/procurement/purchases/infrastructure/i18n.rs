use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "El monto excede el saldo a favor del proveedor",
            "procurement.purchases.errors.amountExceedsSupplierBalance",
        ),
        (
            "Only DRAFT purchases can be confirmed",
            "procurement.purchases.errors.onlyDraftPurchasesCanBeConfirmed",
        ),
        (
            "Only DRAFT purchases can be deleted",
            "procurement.purchases.errors.onlyDraftPurchasesCanBeDeleted",
        ),
        (
            "Only DRAFT purchases can be updated",
            "procurement.purchases.errors.onlyDraftPurchasesCanBeUpdated",
        ),
        (
            "Se requiere contrasena para confirmar compras que exceden el limite de credito",
            "procurement.purchases.errors.aPasswordIsRequiredToConfirmPurchasesThatExceedTheCreditLimit",
        ),
        (
            "Allocation quantity must be greater than zero",
            "procurement.purchases.errors.allocationQuantityMustBeGreaterThanZero",
        ),
        (
            "Unit cost must be greater than or equal to zero",
            "procurement.purchases.errors.unitCostMustBeGreaterThanOrEqualToZero",
        ),
        (
            "PurchaseNumber cannot be blank",
            "procurement.purchases.errors.purchasenumberCannotBeBlank",
        ),
        (
            "Purchase must have at least one line",
            "procurement.purchases.errors.purchaseMustHaveAtLeastOneLine",
        ),
    ],
    prefixes: &[
        (
            "Only DRAFT or CONFIRMED purchases can be cancelled, current: ",
            "procurement.purchases.errors.onlyDraftOrConfirmedPurchasesCanBeCancelled",
        ),
        ("Supplier not found: ", "procurement.purchases.errors.supplierNotFound"),
        (
            "Purchase not found with id: ",
            "procurement.purchases.errors.purchaseNotFound",
        ),
        (
            "Unsupported purchase action: ",
            "procurement.purchases.errors.theRequestedPurchaseActionIsNotSupported",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
