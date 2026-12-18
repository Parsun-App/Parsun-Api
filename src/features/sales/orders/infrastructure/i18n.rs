use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Only DRAFT orders can be confirmed",
            "sales.orders.errors.onlyDraftOrdersCanBeConfirmed",
        ),
        (
            "Only DRAFT orders can be updated",
            "sales.orders.errors.onlyDraftOrdersCanBeUpdated",
        ),
        (
            "Only INVOICED orders can be reverted from invoiced",
            "sales.orders.errors.onlyInvoicedOrdersCanBeRevertedFromInvoiced",
        ),
        (
            "OrderNumber cannot be blank",
            "sales.orders.errors.ordernumberCannotBeBlank",
        ),
        (
            "Order must have at least one line",
            "sales.orders.errors.orderMustHaveAtLeastOneLine",
        ),
    ],
    prefixes: &[
        (
            "Only DRAFT or CONFIRMED orders can be cancelled, current: ",
            "sales.orders.errors.onlyDraftOrConfirmedOrdersCanBeCancelled",
        ),
        ("Order not found with id: ", "sales.orders.errors.orderNotFound"),
        (
            "Unsupported order action: ",
            "sales.orders.errors.theRequestedOrderActionIsNotSupported",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
