use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::portal::application::domain::entity::{Customer, CustomerCreditStatus, CustomerProfile};
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait CustomerRepository {
    async fn find_customer_auth_by_rif(&self, rif: &str) -> Result<Option<Customer>, PortalError>;
    async fn find_customer_auth_by_id(&self, id: Uuid) -> Result<Option<Customer>, PortalError>;
    async fn update_customer_password(&self, id: Uuid, hashed: &str) -> Result<(), PortalError>;
    async fn find_customer_profile(&self, id: Uuid) -> Result<Option<CustomerProfile>, PortalError>;
    async fn customer_name(&self, customer_id: Uuid) -> Result<String, PortalError>;
    async fn customer_credit(&self, customer_id: Uuid) -> Result<(Decimal, Decimal), PortalError>;
    async fn customer_balance(&self, customer_id: Uuid) -> Result<Decimal, PortalError>;
    async fn customer_credit_status(&self, customer_id: Uuid) -> Result<CustomerCreditStatus, PortalError>;
    async fn order_paid_amount(&self, order_id: Uuid) -> Result<Decimal, PortalError>;
}
