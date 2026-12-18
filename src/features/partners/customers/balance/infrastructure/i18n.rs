use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[(
        "Amount exceeds current balance",
        "partners.customers.balance.errors.amountExceedsCurrentBalance",
    )],
    prefixes: &[],
};

pub fn register_messages() {
    register(&MESSAGES);
}
