use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[],
    prefixes: &[(
        "Payment method not found: ",
        "finance.treasury.payment_methods.errors.paymentMethodNotFound",
    )],
};

pub fn register_messages() {
    register(&MESSAGES);
}
