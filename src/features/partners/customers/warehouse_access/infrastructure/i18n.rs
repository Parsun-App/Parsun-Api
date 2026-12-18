use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Customer ID cannot be null",
            "partners.customers.warehouse_access.errors.customerIdCannotBeNull",
        ),
        (
            "Warehouse ID cannot be null",
            "partners.customers.warehouse_access.errors.warehouseIdCannotBeNull",
        ),
        (
            "GrantedBy cannot be null",
            "partners.customers.warehouse_access.errors.grantedbyCannotBeNull",
        ),
    ],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
