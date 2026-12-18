use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Either userId or customerId must be provided",
            "platform.notifications.errors.eitherUseridOrCustomeridMustBeProvided",
        ),
        (
            "Notification does not belong to the current customer",
            "platform.notifications.errors.notificationDoesNotBelongToTheCurrentCustomer",
        ),
        (
            "Notification does not belong to the current user",
            "platform.notifications.errors.notificationDoesNotBelongToTheCurrentUser",
        ),
    ],
    prefixes: &[(
        "Notification not found: ",
        "platform.notifications.errors.notificationNotFound",
    )],
};

pub fn register_messages() {
    register(&MESSAGES);
}
