use laravel::numeric::Decimal;
use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::{Customer, CustomerCreditStatus, CustomerProfile};
use crate::features::portal::application::domain::repository::CustomerRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::customer_queries;

impl CustomerRepository for PostgresPortalRepository {
    async fn find_customer_auth_by_rif(&self, rif: &str) -> Result<Option<Customer>, PortalError> {
        customer_queries::find_customer_by_rif(rif).await
    }

    async fn find_customer_auth_by_id(&self, id: Uuid) -> Result<Option<Customer>, PortalError> {
        customer_queries::find_customer_by_id(id).await
    }

    async fn update_customer_password(&self, id: Uuid, hashed: &str) -> Result<(), PortalError> {
        customer_queries::update_customer_password(id, hashed).await
    }

    async fn find_customer_profile(&self, id: Uuid) -> Result<Option<CustomerProfile>, PortalError> {
        customer_queries::find_customer_profile(id).await
    }

    async fn customer_name(&self, customer_id: Uuid) -> Result<String, PortalError> {
        customer_queries::customer_name(customer_id).await
    }

    async fn customer_credit(&self, customer_id: Uuid) -> Result<(Decimal, Decimal), PortalError> {
        customer_queries::customer_credit(customer_id).await
    }

    async fn customer_balance(&self, customer_id: Uuid) -> Result<Decimal, PortalError> {
        customer_queries::customer_balance(customer_id).await
    }

    async fn customer_credit_status(&self, customer_id: Uuid) -> Result<CustomerCreditStatus, PortalError> {
        customer_queries::customer_credit_status(customer_id).await
    }

    async fn order_paid_amount(&self, order_id: Uuid) -> Result<Decimal, PortalError> {
        customer_queries::order_paid_amount(order_id).await
    }
}
