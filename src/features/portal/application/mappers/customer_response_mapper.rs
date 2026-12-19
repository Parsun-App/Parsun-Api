use crate::features::portal::application::domain::entity::{
    Customer, CustomerProfile, Notification, PaymentMethod, Product,
};
use crate::features::portal::application::dto::response::{
    AddressResponse, CustomerSummaryResponse, NotificationResponse, PaymentMethodResponse, PortalDashboardResponse,
    PortalProductResponse, PortalProfileResponse, RecentActivityItem,
};
use crate::features::portal::application::mappers::money;

pub struct CustomerResponseMapper;

impl CustomerResponseMapper {
    pub fn to_summary(customer: &Customer) -> CustomerSummaryResponse {
        CustomerSummaryResponse {
            id: customer.id,
            legal_name: customer.legal_name.clone(),
            rif: customer.rif.clone(),
            alias: customer.alias.clone(),
            price_type_id: customer.price_type_id,
            payment_type: customer.payment_type.clone(),
        }
    }

    pub fn to_profile(profile: &CustomerProfile) -> PortalProfileResponse {
        PortalProfileResponse {
            id: profile.id,
            code: profile.code,
            legal_name: profile.legal_name.clone(),
            kind: profile.kind.clone(),
            rif: profile.rif.clone(),
            alias: profile.alias.clone(),
            payment_type: profile.payment_type.clone(),
            credit_days: profile.credit_days,
            credit_limit: money(&profile.credit_limit),
            current_balance: money(&profile.current_balance),
            active: profile.active,
            portal_access: profile.portal_access,
            price_type_id: profile.price_type_id,
            notes: profile.notes.clone(),
            emails: profile.emails.clone(),
            phones: profile.phones.clone(),
            addresses: profile
                .addresses
                .iter()
                .map(|address| AddressResponse {
                    id: address.id.to_string(),
                    customer_id: address.customer_id.to_string(),
                    address: address.address.clone(),
                    billing: address.billing,
                    active: address.active,
                })
                .collect(),
        }
    }

    pub fn to_product(product: &Product) -> PortalProductResponse {
        PortalProductResponse {
            id: product.id.to_string(),
            code: product.code.clone(),
            name: product.name.clone(),
            description: product.description.clone(),
            category_id: product.category_id.map(|id| id.to_string()),
            category_name: product.category_name.clone(),
            active: product.active,
            photo: product.photo.clone(),
            price: money(&product.price),
            available_stock: money(&product.available_stock),
        }
    }

    pub fn to_notification(notification: &Notification) -> NotificationResponse {
        let (title, message) =
            crate::shared::infrastructure::i18n::notification::translate_notification_for(
                "es",
                &notification.title,
                &notification.message,
                notification.title_key.as_deref(),
                notification.message_key.as_deref(),
                &notification.message_arguments,
            );
        NotificationResponse {
            id: notification.id,
            kind: notification.kind.clone(),
            title,
            message,
            reference_type: notification.reference_type.clone(),
            reference_id: notification.reference_id,
            is_read: notification.is_read,
            created_at: notification.created_at.clone(),
            read_at: notification.read_at.clone(),
        }
    }

    pub fn to_payment_method(method: &PaymentMethod) -> PaymentMethodResponse {
        PaymentMethodResponse {
            id: method.id,
            code: method.code.clone(),
            name: method.name.clone(),
            description: method.description.clone(),
            is_active: method.active,
            has_associated_records: false,
            created_at: method.created_at.clone(),
            updated_at: method.updated_at.clone(),
        }
    }

    pub fn recent_activity(
        kind: &str,
        id: String,
        number: String,
        status: String,
        amount: f64,
        date: Option<String>,
    ) -> RecentActivityItem {
        RecentActivityItem {
            kind: kind.to_owned(),
            id,
            number,
            status,
            amount,
            date,
        }
    }

    pub fn empty_dashboard() -> PortalDashboardResponse {
        PortalDashboardResponse {
            draft_quotes: 0,
            confirmed_orders: 0,
            pending_invoices: 0,
            pending_amount: 0.0,
            available_balance: 0.0,
            recent_activity: Vec::new(),
            pending_orders: 0,
        }
    }
}
