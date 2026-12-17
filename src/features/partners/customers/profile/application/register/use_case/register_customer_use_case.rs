use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::profile::application::dto::request::address_request::AddressRequest;
use crate::features::partners::customers::profile::application::dto::request::email_request::EmailRequest;
use crate::features::partners::customers::profile::application::dto::request::phone_request::PhoneRequest;
use crate::features::partners::customers::profile::application::mappers::customer_mapper::CustomerMapper;
use crate::features::partners::customers::profile::application::register::request::create_customer_request::CreateCustomerRequest;
use crate::features::partners::customers::profile::application::register::response::customer_create_response::CustomerCreateResponse;
use crate::features::partners::customers::profile::domain::entity::customer::{Customer, CustomerError};
use crate::features::partners::customers::profile::domain::repository::customer_repository::CustomerRepository;
use crate::features::partners::customers::profile::domain::valueobjects::rif::Rif;
use crate::features::partners::customers::profile::infrastructure::integration::local_portal_password_encoder::LocalPortalPasswordEncoder;
use crate::features::partners::customers::warehouse_access::domain::entity::customer_warehouse_access::CustomerWarehouseAccess;
use crate::features::partners::customers::warehouse_access::domain::repository::customer_warehouse_access_repository::CustomerWarehouseAccessRepository;

pub struct RegisterCustomerUseCase<R: CustomerRepository, W: CustomerWarehouseAccessRepository> {
    repository: R,
    warehouse_repository: W,
}

impl<R: CustomerRepository, W: CustomerWarehouseAccessRepository> RegisterCustomerUseCase<R, W> {
    pub fn new(repository: R, warehouse_repository: W) -> Self {
        Self {
            repository,
            warehouse_repository,
        }
    }

    pub async fn execute(
        &self,
        request: CreateCustomerRequest,
        granted_by: Uuid,
    ) -> Result<CustomerCreateResponse, CustomerError> {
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
        if self.repository.exists_by_rif(rif.value()).await? {
            return Err(CustomerError::DuplicateRif(rif.value().to_owned()));
        }

        let address_requests = request.addresses.unwrap_or_default();
        if address_requests.is_empty() {
            return Err(CustomerError::Validation(
                "At least one address is required".into(),
            ));
        }
        let warehouse_ids = request.warehouse_ids.unwrap_or_default();
        if warehouse_ids.is_empty() {
            return Err(CustomerError::Validation(
                "At least one warehouse is required".into(),
            ));
        }

        let code = self.repository.next_code().await?;
        let mut customer = Customer::create(
            code,
            &legal_name,
            &kind,
            rif.value(),
            &alias,
            credit_days,
            credit_limit,
        )?;

        if !active {
            customer.deactivate();
        }

        if request.portal_access.unwrap_or(false) {
            let encoded = LocalPortalPasswordEncoder::encode(rif.value()).await?;
            customer.enable_portal_access(&encoded)?;
        }

        customer.update_notes(request.notes);
        customer.update_price_type_id(request.price_type_id);

        apply_emails(&mut customer, request.emails.unwrap_or_default())?;
        apply_phones(&mut customer, request.phones.unwrap_or_default())?;
        apply_addresses(&mut customer, address_requests)?;

        for warehouse_id in &warehouse_ids {
            let warehouse = self
                .warehouse_repository
                .find_warehouse(*warehouse_id)
                .await
                .map_err(|error| CustomerError::Infrastructure(error.to_string()))?;
            if warehouse.is_none() {
                return Err(CustomerError::WarehouseNotFound(*warehouse_id));
            }
        }

        let saved = self.repository.save(&customer).await?;
        for warehouse_id in warehouse_ids {
            let access = CustomerWarehouseAccess::create(saved.id, warehouse_id, granted_by);
            self.warehouse_repository
                .save(&access)
                .await
                .map_err(|error| CustomerError::Infrastructure(error.to_string()))?;
        }
        Ok(CustomerMapper::to_create(&saved))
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
