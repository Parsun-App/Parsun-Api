use uuid::Uuid;

use crate::features::partners::customers::profile::application::portal::request::change_customer_portal_password_request::ChangeCustomerPortalPasswordRequest;
use crate::features::partners::customers::profile::domain::entity::customer::CustomerError;
use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;
use crate::features::partners::customers::profile::infrastructure::integration::local_portal_password_encoder::LocalPortalPasswordEncoder;

pub struct ChangeCustomerPortalPasswordUseCase<R: CustomerRepository> {
    repository: R,
}

impl<R: CustomerRepository> ChangeCustomerPortalPasswordUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: ChangeCustomerPortalPasswordRequest,
    ) -> Result<(), CustomerError> {
        let password = match request.new_password {
            Some(value) if !value.trim().is_empty() => value,
            _ => {
                return Err(CustomerError::Validation(
                    "New password is required".into(),
                ))
            }
        };
        let length = password.chars().count();
        if !(6..=100).contains(&length) {
            return Err(CustomerError::Validation(
                "Password must contain between 6 and 100 characters".into(),
            ));
        }
        let mut customer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| CustomerError::NotFound(format!("Customer not found with id: {id}")))?;
        let encoded = LocalPortalPasswordEncoder::encode(&password).await?;
        customer.change_portal_password(&encoded)?;
        self.repository.save(&customer).await?;
        Ok(())
    }
}
