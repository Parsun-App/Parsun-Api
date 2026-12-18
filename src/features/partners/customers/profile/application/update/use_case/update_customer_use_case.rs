use uuid::Uuid;

use crate::features::partners::customers::profile::application::dto::request::address_request::AddressRequest;
use crate::features::partners::customers::profile::application::dto::request::email_request::EmailRequest;
use crate::features::partners::customers::profile::application::dto::request::phone_request::PhoneRequest;
use crate::features::partners::customers::profile::application::dto::response::customer_detail_response::CustomerDetailResponse;
use crate::features::partners::customers::profile::application::mappers::customer_mapper::CustomerMapper;
use crate::features::partners::customers::profile::application::update::request::update_customer_request::UpdateCustomerRequest;
use crate::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;
use crate::features::partners::customers::profile::domain::valueobjects::rif::Rif;
use crate::features::partners::customers::profile::infrastructure::integration::local_portal_password_encoder::LocalPortalPasswordEncoder;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct UpdateCustomerUseCase<R: CustomerRepository> {
    repository: R,
}

impl<R: CustomerRepository> UpdateCustomerUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateCustomerRequest,
    ) -> Result<CustomerDetailResponse, CustomerError> {
        self.execute_with_actor(id, request, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: Uuid,
        request: UpdateCustomerRequest,
        actor_id: Option<Uuid>,
    ) -> Result<CustomerDetailResponse, CustomerError> {
        let mut customer = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| CustomerError::NotFound(format!("Customer not found with id: {id}")))?;
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle_if_changed(actor_id, customer.active, request.active)
                .await
                .map_err(|error| CustomerError::Forbidden(error.to_string()))?;
        }

        let legal_name = required_text(request.legal_name, "Legal name is required")?;
        let kind = required_text(request.kind, "Customer type is required")?;
        let rif_raw = required_text(request.rif, "RIF is required")?;
        let alias = required_text(request.alias, "Alias is required")?;
        let credit_days = request
            .credit_days
            .ok_or_else(|| CustomerError::Validation("Credit days is required".into()))?;
        let credit_limit = request
            .credit_limit
            .ok_or_else(|| CustomerError::Validation("Credit limit is required".into()))?;
        let active = request
            .active
            .ok_or_else(|| CustomerError::Validation("Active status is required".into()))?;

        let rif = Rif::new(&rif_raw)?;
        if self
            .repository
            .exists_by_rif_excluding(rif.value(), id)
            .await?
        {
            return Err(CustomerError::DuplicateRif(rif.value().to_owned()));
        }

        customer.update_legal_name(&legal_name)?;
        customer.update_type(&kind)?;
        customer.update_rif(rif.value())?;
        customer.update_alias(&alias)?;
        customer.update_credit_days(credit_days)?;
        customer.update_credit_limit(credit_limit)?;
        customer.update_notes(request.notes);
        customer.update_price_type_id(request.price_type_id);

        if active {
            customer.activate();
        } else {
            customer.deactivate();
        }

        if let Some(portal_access) = request.portal_access {
            if !portal_access {
                customer.disable_portal_access();
            } else {
                match customer.portal_password.clone() {
                    Some(password) if !password.trim().is_empty() => {
                        customer.enable_portal_access(&password)?;
                    }
                    _ => {
                        let encoded = LocalPortalPasswordEncoder::encode(rif.value()).await?;
                        customer.enable_portal_access(&encoded)?;
                    }
                }
            }
        }

        let addresses = request.addresses.unwrap_or_default();
        if addresses.is_empty() {
            return Err(CustomerError::Validation(
                "At least one address is required".into(),
            ));
        }

        customer.clear_emails();
        customer.clear_phones();
        customer.clear_addresses();
        apply_emails(&mut customer, request.emails.unwrap_or_default())?;
        apply_phones(&mut customer, request.phones.unwrap_or_default())?;
        apply_addresses(&mut customer, addresses)?;

        let saved = self.repository.save(&customer).await?;
        let deletable = !self.repository.has_associated_records(saved.id).await?;
        Ok(CustomerMapper::to_detail(&saved, deletable))
    }
}

fn required_text(value: Option<String>, message: &str) -> Result<String, CustomerError> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(CustomerError::Validation(message.into())),
    }
}

fn apply_emails(customer: &mut Customer, emails: Vec<EmailRequest>) -> Result<(), CustomerError> {
    for email in emails {
        let raw = required_text(email.email, "Email is required")?;
        customer.add_email(&raw)?;
    }
    Ok(())
}

fn apply_phones(customer: &mut Customer, phones: Vec<PhoneRequest>) -> Result<(), CustomerError> {
    for phone in phones {
        let raw = required_text(phone.phone, "Phone number is required")?;
        customer.add_phone(&raw)?;
    }
    Ok(())
}

fn apply_addresses(
    customer: &mut Customer,
    addresses: Vec<AddressRequest>,
) -> Result<(), CustomerError> {
    for address in addresses {
        let raw = required_text(address.address, "Address is required")?;
        let billing = address
            .billing
            .ok_or_else(|| CustomerError::Validation("Billing flag is required".into()))?;
        let active = address
            .active
            .ok_or_else(|| CustomerError::Validation("Active flag is required".into()))?;
        customer.add_address(&raw, billing, active)?;
    }
    Ok(())
}
