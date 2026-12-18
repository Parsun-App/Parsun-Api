use uuid::Uuid;

use crate::features::partners::suppliers::application::dto::request::address_request::AddressRequest;
use crate::features::partners::suppliers::application::dto::request::email_request::EmailRequest;
use crate::features::partners::suppliers::application::dto::request::phone_request::PhoneRequest;
use crate::features::partners::suppliers::application::dto::response::supplier_detail_response::SupplierDetailResponse;
use crate::features::partners::suppliers::application::mappers::supplier_mapper::SupplierMapper;
use crate::features::partners::suppliers::application::update::request::update_supplier_request::UpdateSupplierRequest;
use crate::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use crate::features::partners::suppliers::domain::repository::supplier_repository::SupplierRepository;
use crate::features::platform::auth::authorization::application::services::access_service;

pub struct UpdateSupplierUseCase<R: SupplierRepository> {
    repository: R,
}

impl<R: SupplierRepository> UpdateSupplierUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        id: Uuid,
        request: UpdateSupplierRequest,
    ) -> Result<SupplierDetailResponse, SupplierError> {
        self.execute_with_actor(id, request, None).await
    }

    pub async fn execute_with_actor(
        &self,
        id: Uuid,
        request: UpdateSupplierRequest,
        actor_id: Option<Uuid>,
    ) -> Result<SupplierDetailResponse, SupplierError> {
        let mut supplier = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| SupplierError::NotFound(format!("Supplier not found with id: {id}")))?;
        if let Some(actor_id) = actor_id {
            access_service::require_active_toggle_if_changed(actor_id, supplier.active, request.active)
                .await
                .map_err(|error| SupplierError::Forbidden(error.to_string()))?;
        }
        let legal_name = required_text(request.legal_name, "Legal name is required")?;
        let kind = required_text(request.kind, "Supplier type is required")?;
        let rif = required_text(request.rif, "RIF is required")?;
        let alias = required_text(request.alias, "Alias is required")?;
        let active = request
            .active
            .ok_or_else(|| SupplierError::Validation("Active status is required".into()))?;
        let emails = request
            .emails
            .filter(|items| !items.is_empty())
            .ok_or_else(|| SupplierError::Validation("At least one email is required".into()))?;
        let phones = request
            .phones
            .filter(|items| !items.is_empty())
            .ok_or_else(|| SupplierError::Validation("At least one phone is required".into()))?;
        let addresses = request
            .addresses
            .filter(|items| !items.is_empty())
            .ok_or_else(|| SupplierError::Validation("At least one address is required".into()))?;

        supplier.update_legal_name(&legal_name)?;
        supplier.update_type(&kind)?;
        supplier.update_rif(&rif)?;
        supplier.update_alias(&alias)?;
        supplier.update_notes(request.notes);
        if let Some(credit_days) = request.credit_days {
            supplier.update_credit_days(credit_days)?;
        }
        if let Some(credit_limit) = request.credit_limit {
            supplier.update_credit_limit(credit_limit)?;
        }
        if active {
            supplier.activate();
        } else {
            supplier.deactivate();
        }

        supplier.clear_emails();
        supplier.clear_phones();
        supplier.clear_addresses();
        apply_emails(&mut supplier, emails)?;
        apply_phones(&mut supplier, phones)?;
        apply_addresses(&mut supplier, addresses)?;

        let saved = self.repository.save(&supplier).await?;
        let deletable = !self.repository.has_purchases(saved.id).await?;
        Ok(SupplierMapper::to_detail(&saved, deletable))
    }
}

fn required_text(value: Option<String>, message: &str) -> Result<String, SupplierError> {
    match value {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(SupplierError::Validation(message.into())),
    }
}

fn apply_emails(supplier: &mut Supplier, emails: Vec<EmailRequest>) -> Result<(), SupplierError> {
    for email in emails {
        let raw = required_text(email.email, "Email is required")?;
        supplier.add_email(&raw)?;
    }
    Ok(())
}

fn apply_phones(supplier: &mut Supplier, phones: Vec<PhoneRequest>) -> Result<(), SupplierError> {
    for phone in phones {
        let raw = required_text(phone.phone, "Phone number is required")?;
        supplier.add_phone(&raw)?;
    }
    Ok(())
}

fn apply_addresses(
    supplier: &mut Supplier,
    addresses: Vec<AddressRequest>,
) -> Result<(), SupplierError> {
    for address in addresses {
        let raw = required_text(address.address, "Address is required")?;
        let billing = address
            .billing
            .ok_or_else(|| SupplierError::Validation("Billing flag is required".into()))?;
        let active = address
            .active
            .ok_or_else(|| SupplierError::Validation("Active flag is required".into()))?;
        supplier.add_address(&raw, billing, active)?;
    }
    Ok(())
}
