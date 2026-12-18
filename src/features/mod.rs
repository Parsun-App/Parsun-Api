pub mod analytics;
pub mod catalog;
pub mod finance;
pub mod inventory;
pub mod partners;
pub mod permissions;
pub mod platform;
pub mod portal;
pub mod procurement;
pub mod routes;
pub mod sales;

pub fn register_business_messages() {
    static REGISTERED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    REGISTERED.get_or_init(|| {
        catalog::categories::infrastructure::i18n::register_messages();
        catalog::price_types::infrastructure::i18n::register_messages();
        catalog::products::infrastructure::i18n::register_messages();
        finance::treasury::payment_methods::infrastructure::i18n::register_messages();
        finance::treasury::payments::collection::infrastructure::i18n::register_messages();
        inventory::warehouses::management::infrastructure::i18n::register_messages();
        inventory::warehouses::stock::infrastructure::i18n::register_messages();
        partners::customers::balance::infrastructure::i18n::register_messages();
        partners::customers::profile::infrastructure::i18n::register_messages();
        partners::customers::warehouse_access::infrastructure::i18n::register_messages();
        partners::suppliers::infrastructure::i18n::register_messages();
        platform::auth::authentication::infrastructure::i18n::register_messages();
        platform::auth::authorization::infrastructure::i18n::register_messages();
        platform::auth::department::infrastructure::i18n::register_messages();
        platform::auth::mfa::infrastructure::i18n::register_messages();
        platform::auth::preferences::infrastructure::i18n::register_messages();
        platform::auth::role::infrastructure::i18n::register_messages();
        platform::auth::token::infrastructure::i18n::register_messages();
        platform::auth::user::infrastructure::i18n::register_messages();
        platform::notifications::infrastructure::i18n::register_messages();
        procurement::purchases::infrastructure::i18n::register_messages();
        sales::invoices::infrastructure::i18n::register_messages();
        sales::orders::infrastructure::i18n::register_messages();
        sales::quotes::infrastructure::i18n::register_messages();
    });
}
