use laravel::numeric::Decimal;
use uuid::Uuid;

use super::customer_address::CustomerAddress;
use super::customer_email::CustomerEmail;
use super::customer_phone::CustomerPhone;
use crate::features::partners::customers::profile::domain::valueobjects::credit_days::CreditDays;
use crate::features::partners::customers::profile::domain::valueobjects::credit_limit::CreditLimit;
use crate::features::partners::customers::profile::domain::valueobjects::customer_alias::CustomerAlias;
use crate::features::partners::customers::profile::domain::valueobjects::customer_type::CustomerType;
use crate::features::partners::customers::profile::domain::valueobjects::email_address::EmailAddress;
use crate::features::partners::customers::profile::domain::valueobjects::legal_name::LegalName;
use crate::features::partners::customers::profile::domain::valueobjects::phone_number::PhoneNumber;
use crate::features::partners::customers::profile::domain::valueobjects::rif::Rif;

#[derive(Debug, thiserror::Error)]
pub enum CustomerError {
    #[error("Customer not found with id: {0}")]
    NotFound(String),
    #[error("A customer with RIF {0} is already registered")]
    DuplicateRif(String),
    #[error("Customer {0} has associated records and cannot be deleted")]
    HasAssociatedRecords(String),
    #[error("Warehouse not found with id: {0}")]
    WarehouseNotFound(Uuid),
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Forbidden(String),
    #[error("Infrastructure error: {0}")]
    Infrastructure(String),
}

impl From<laravel::Error> for CustomerError {
    fn from(value: laravel::Error) -> Self {
        Self::Infrastructure(value.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Customer {
    pub id: Uuid,
    pub code: i64,
    pub legal_name: String,
    pub kind: CustomerType,
    pub rif: String,
    pub alias: String,
    pub credit_days: i32,
    pub credit_limit: Decimal,
    pub active: bool,
    pub portal_access: bool,
    pub portal_password: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub emails: Vec<CustomerEmail>,
    pub phones: Vec<CustomerPhone>,
    pub addresses: Vec<CustomerAddress>,
    pub notes: Option<String>,
    pub price_type_id: Option<Uuid>,
}

impl Customer {
    pub fn create(
        code: i64,
        legal_name: &str,
        kind_raw: &str,
        rif_raw: &str,
        alias_raw: &str,
        credit_days: i32,
        credit_limit: Decimal,
    ) -> Result<Self, CustomerError> {
        if code <= 0 {
            return Err(CustomerError::Validation(
                "Customer code must be a positive number".into(),
            ));
        }
        let legal_name = LegalName::new(legal_name)?.value().to_owned();
        let kind = CustomerType::parse(kind_raw)?;
        let rif = Rif::new(rif_raw)?.value().to_owned();
        let alias = CustomerAlias::new(alias_raw)?.value().to_owned();
        let credit_days = CreditDays::new(credit_days)?.value();
        let credit_limit = CreditLimit::new(credit_limit)?.value();
        Ok(Self {
            id: Uuid::new_v4(),
            code,
            legal_name,
            kind,
            rif,
            alias,
            credit_days,
            credit_limit,
            active: true,
            portal_access: false,
            portal_password: None,
            created_at: String::new(),
            updated_at: String::new(),
            emails: Vec::new(),
            phones: Vec::new(),
            addresses: Vec::new(),
            notes: None,
            price_type_id: None,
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
        active: bool,
        portal_access: bool,
        portal_password: Option<String>,
        created_at: String,
        updated_at: String,
        emails: Vec<CustomerEmail>,
        phones: Vec<CustomerPhone>,
        addresses: Vec<CustomerAddress>,
        notes: Option<String>,
        price_type_id: Option<Uuid>,
    ) -> Result<Self, CustomerError> {
        Ok(Self {
            id,
            code,
            legal_name,
            kind: CustomerType::parse(&kind)?,
            rif,
            alias,
            credit_days,
            credit_limit,
            active,
            portal_access,
            portal_password,
            created_at,
            updated_at,
            emails,
            phones,
            addresses,
            notes,
            price_type_id,
        })
    }

    pub fn update_legal_name(&mut self, raw: &str) -> Result<(), CustomerError> {
        self.legal_name = LegalName::new(raw)?.value().to_owned();
        Ok(())
    }

    pub fn update_type(&mut self, raw: &str) -> Result<(), CustomerError> {
        self.kind = CustomerType::parse(raw)?;
        Ok(())
    }

    pub fn update_rif(&mut self, raw: &str) -> Result<(), CustomerError> {
        self.rif = Rif::new(raw)?.value().to_owned();
        Ok(())
    }

    pub fn update_alias(&mut self, raw: &str) -> Result<(), CustomerError> {
        self.alias = CustomerAlias::new(raw)?.value().to_owned();
        Ok(())
    }

    pub fn update_credit_days(&mut self, raw: i32) -> Result<(), CustomerError> {
        self.credit_days = CreditDays::new(raw)?.value();
        Ok(())
    }

    pub fn update_credit_limit(&mut self, raw: Decimal) -> Result<(), CustomerError> {
        self.credit_limit = CreditLimit::new(raw)?.value();
        Ok(())
    }

    pub fn update_notes(&mut self, notes: Option<String>) {
        self.notes = notes;
    }

    pub fn update_price_type_id(&mut self, price_type_id: Option<Uuid>) {
        self.price_type_id = price_type_id;
    }

    pub fn add_email(&mut self, raw: &str) -> Result<(), CustomerError> {
        let email = EmailAddress::new(raw)?.value().to_owned();
        self.emails.push(CustomerEmail {
            id: Uuid::new_v4(),
            customer_id: self.id,
            email,
        });
        Ok(())
    }

    pub fn add_phone(&mut self, raw: &str) -> Result<(), CustomerError> {
        let phone = PhoneNumber::new(raw)?.value().to_owned();
        self.phones.push(CustomerPhone {
            id: Uuid::new_v4(),
            customer_id: self.id,
            phone,
        });
        Ok(())
    }

    pub fn add_address(
        &mut self,
        raw: &str,
        billing: bool,
        active: bool,
    ) -> Result<(), CustomerError> {
        if raw.trim().is_empty() {
            return Err(CustomerError::Validation(
                "Address cannot be null or blank".into(),
            ));
        }
        if billing {
            for address in &mut self.addresses {
                address.billing = false;
            }
        }
        self.addresses.push(CustomerAddress {
            id: Uuid::new_v4(),
            customer_id: self.id,
            address: raw.trim().to_owned(),
            billing,
            active,
            created_at: String::new(),
        });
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

    pub fn enable_portal_access(&mut self, encoded_password: &str) -> Result<(), CustomerError> {
        if encoded_password.trim().is_empty() {
            return Err(CustomerError::Validation(
                "Portal password cannot be empty".into(),
            ));
        }
        self.portal_access = true;
        self.portal_password = Some(encoded_password.to_owned());
        Ok(())
    }

    pub fn disable_portal_access(&mut self) {
        self.portal_access = false;
    }

    pub fn change_portal_password(&mut self, encoded_password: &str) -> Result<(), CustomerError> {
        if encoded_password.trim().is_empty() {
            return Err(CustomerError::Validation(
                "Portal password cannot be empty".into(),
            ));
        }
        self.portal_password = Some(encoded_password.to_owned());
        Ok(())
    }

    pub fn payment_type(&self) -> &'static str {
        if self.credit_limit > Decimal::from(0i64) {
            "CREDIT"
        } else {
            "CASH"
        }
    }

    pub fn sorted_addresses(&self) -> Vec<CustomerAddress> {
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
