use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[],
    prefixes: &[
        ("File not found: ", "shared.storage.errors.fileNotFound"),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
