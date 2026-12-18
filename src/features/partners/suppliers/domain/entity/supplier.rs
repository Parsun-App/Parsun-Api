use laravel::numeric::Decimal;
use uuid::Uuid;

use super::supplier_address::SupplierAddress;
use super::supplier_email::SupplierEmail;
use super::supplier_phone::SupplierPhone;
use crate::features::partners::suppliers::domain::valueobjects::credit_days::CreditDays;
use crate::features::partners::suppliers::domain::valueobjects::credit_limit::CreditLimit;
use crate::features::partners::suppliers::domain::valueobjects::email_address::EmailAddress;
use crate::features::partners::suppliers::domain::valueobjects::legal_name::LegalName;
use crate::features::partners::suppliers::domain::valueobjects::phone_number::PhoneNumber;
use crate::features::partners::suppliers::domain::valueobjects::rif::Rif;
use crate::features::partners::suppliers::domain::valueobjects::supplier_alias::SupplierAlias;
use crate::features::partners::suppliers::domain::valueobjects::supplier_type::SupplierType;

#[derive(Debug, thiserror::Error)]
pub enum SupplierError {
    #[error("Supplier not found with id: {0}")]
    NotFound(String),
    #[error("No se puede eliminar el proveedor {0} porque tiene compras asociadas")]
    HasAssociatedRecords(String),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for SupplierError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Supplier {
    pub id: Uuid,
    pub code: i64,
    pub legal_name: String,
    pub alias: String,
    pub kind: SupplierType,
    pub rif: String,
    pub credit_days: i32,
    pub credit_limit: Decimal,
    pub notes: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub emails: Vec<SupplierEmail>,
    pub phones: Vec<SupplierPhone>,
    pub addresses: Vec<SupplierAddress>,
}

impl Supplier {
    pub fn create(
        code: i64,
        legal_name: &str,
        kind_raw: &str,
        rif_raw: &str,
        alias_raw: &str,
    ) -> Result<Self, SupplierError> {
        if code <= 0 {
            return Err(SupplierError::Validation(
                "Supplier code must be a positive number".into(),
            ));
        }
        let legal_name = LegalName::new(legal_name)?.value().to_owned();
        let kind = SupplierType::parse(kind_raw)?;
        let rif = Rif::new(rif_raw)?.value().to_owned();
        let alias = SupplierAlias::new(alias_raw)?.value().to_owned();
        Ok(Self {
            id: Uuid::new_v4(),
            code,
            legal_name,
            alias,
            kind,
            rif,
            credit_days: 0,
            credit_limit: Decimal::from(0i64),
            notes: None,
            active: true,
            created_at: String::new(),
            updated_at: String::new(),
            emails: Vec::new(),
            phones: Vec::new(),
            addresses: Vec::new(),
        })
    }

    pub fn reconstitute(
        id: Uuid,
        code: i64,
        legal_name: String,
        kind: String,
        rif: String,
        alias: String,
        credit_days: i32,
        credit_limit: Decimal,
        notes: Option<String>,
        active: bool,
        created_at: String,
        updated_at: String,
        emails: Vec<SupplierEmail>,
        phones: Vec<SupplierPhone>,
        addresses: Vec<SupplierAddress>,
    ) -> Result<Self, SupplierError> {
        Ok(Self {
            id,
            code,
            legal_name,
            alias,
            kind: SupplierType::parse(&kind)?,
            rif,
            credit_days,
            credit_limit,
            notes,
            active,
            created_at,
            updated_at,
            emails,
            phones,
            addresses,
        })
    }

    pub fn update_legal_name(&mut self, raw: &str) -> Result<(), SupplierError> {
        self.legal_name = LegalName::new(raw)?.value().to_owned();
        Ok(())
    }

    pub fn update_type(&mut self, raw: &str) -> Result<(), SupplierError> {
        self.kind = SupplierType::parse(raw)?;
        Ok(())
    }

    pub fn update_rif(&mut self, raw: &str) -> Result<(), SupplierError> {
        self.rif = Rif::new(raw)?.value().to_owned();
        Ok(())
    }

    pub fn update_alias(&mut self, raw: &str) -> Result<(), SupplierError> {
        self.alias = SupplierAlias::new(raw)?.value().to_owned();
        Ok(())
    }

    pub fn update_credit_days(&mut self, raw: i32) -> Result<(), SupplierError> {
        self.credit_days = CreditDays::new(raw)?.value();
        Ok(())
    }

    pub fn update_credit_limit(&mut self, raw: Decimal) -> Result<(), SupplierError> {
        self.credit_limit = CreditLimit::new(raw)?.value();
        Ok(())
    }

    pub fn update_notes(&mut self, notes: Option<String>) {
        self.notes = notes;
    }

    pub fn add_email(&mut self, raw: &str) -> Result<(), SupplierError> {
        let email = EmailAddress::new(raw)?.value().to_owned();
        self.emails.push(SupplierEmail::create(self.id, email));
        Ok(())
    }

    pub fn add_phone(&mut self, raw: &str) -> Result<(), SupplierError> {
        let phone = PhoneNumber::new(raw)?.value().to_owned();
        self.phones.push(SupplierPhone::create(self.id, phone));
        Ok(())
    }

    pub fn add_address(
        &mut self,
        raw: &str,
        billing: bool,
        active: bool,
    ) -> Result<(), SupplierError> {
        if raw.trim().is_empty() {
            return Err(SupplierError::Validation(
                "Address cannot be null or blank".into(),
            ));
        }
        if billing {
            for address in &mut self.addresses {
                address.billing = false;
            }
        }
        self.addresses
            .push(SupplierAddress::create(self.id, raw.trim().to_owned(), billing, active));
        Ok(())
    }

    pub fn clear_emails(&mut self) {
        self.emails.clear();
    }

    pub fn clear_phones(&mut self) {
        self.phones.clear();
    }

    pub fn clear_addresses(&mut self) {
        self.addresses.clear();
    }

    pub fn activate(&mut self) {
        self.active = true;
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }

    pub fn sorted_addresses(&self) -> Vec<SupplierAddress> {
        let mut addresses = self.addresses.clone();
        addresses.sort_by(|left, right| {
            let left_billing = if left.billing { 0 } else { 1 };
            let right_billing = if right.billing { 0 } else { 1 };
            left_billing
                .cmp(&right_billing)
                .then_with(|| left.created_at.cmp(&right.created_at))
        });
        addresses
    }
}
