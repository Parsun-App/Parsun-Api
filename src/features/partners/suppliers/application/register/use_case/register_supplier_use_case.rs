use crate::features::partners::suppliers::application::dto::request::address_request::AddressRequest;
use crate::features::partners::suppliers::application::dto::request::email_request::EmailRequest;
use crate::features::partners::suppliers::application::dto::request::phone_request::PhoneRequest;
use crate::features::partners::suppliers::application::dto::response::supplier_create_response::SupplierCreateResponse;
use crate::features::partners::suppliers::application::mappers::supplier_mapper::SupplierMapper;
use crate::features::partners::suppliers::application::register::request::create_supplier_request::CreateSupplierRequest;
use crate::features::partners::suppliers::domain::entity::supplier::{Supplier, SupplierError};
use crate::features::partners::suppliers::domain::repository::supplier_repository::SupplierRepository;

pub struct RegisterSupplierUseCase<R: SupplierRepository> {
    repository: R,
}

impl<R: SupplierRepository> RegisterSupplierUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(
        &self,
        request: CreateSupplierRequest,
    ) -> Result<SupplierCreateResponse, SupplierError> {
        let legal_name = required_text(request.legal_name, "Legal name is required")?;
        let kind = required_text(request.kind, "Supplier type is required")?;
        let rif = required_text(request.rif, "RIF is required")?;
        let alias = required_text(request.alias, "Alias is required")?;
        let emails = request
            .emails
            .ok_or_else(|| SupplierError::Validation("Emails list is required".into()))?;
        let phones = request
            .phones
            .ok_or_else(|| SupplierError::Validation("Phones list is required".into()))?;
        let addresses = request
            .addresses
            .ok_or_else(|| SupplierError::Validation("Addresses list is required".into()))?;
        if addresses.is_empty() {
            return Err(SupplierError::Validation(
                "At least one address is required".into(),
            ));
        }
        let code = self.repository.next_code().await?;
        let mut supplier = Supplier::create(code, &legal_name, &kind, &rif, &alias)?;
        supplier.update_notes(request.notes);
        if let Some(credit_days) = request.credit_days {
            supplier.update_credit_days(credit_days)?;
        }
        if let Some(credit_limit) = request.credit_limit {
            supplier.update_credit_limit(credit_limit)?;
        }
        apply_emails(&mut supplier, emails)?;
        apply_phones(&mut supplier, phones)?;
        apply_addresses(&mut supplier, addresses)?;
        let saved = self.repository.save(&supplier).await?;
        Ok(SupplierMapper::to_create(&saved))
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
