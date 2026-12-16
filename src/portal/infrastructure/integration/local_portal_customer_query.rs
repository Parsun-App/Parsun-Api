use uuid::Uuid;

use crate::portal::application::exceptions::portal_exception::PortalError;
use crate::portal::application::domain::entity::Customer;
use crate::portal::infrastructure::persistence::repositories::customer_queries;

pub struct LocalPortalCustomerQuery;

impl LocalPortalCustomerQuery {
    pub async fn find_by_rif(rif: &str) -> Result<Option<Customer>, PortalError> {
        customer_queries::find_customer_by_rif(rif).await
    }

    pub async fn find_by_id(id: Uuid) -> Result<Option<Customer>, PortalError> {
        customer_queries::find_customer_by_id(id).await
    }
}
