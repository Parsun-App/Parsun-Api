use crate::shared::infrastructure::numeric::decimal_json;
use crate::features::partners::suppliers::application::dto::response::address_response::AddressResponse;
use crate::features::partners::suppliers::application::dto::response::email_response::EmailResponse;
use crate::features::partners::suppliers::application::dto::response::phone_response::PhoneResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_create_response::SupplierCreateResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_detail_response::SupplierDetailResponse;
use crate::features::partners::suppliers::application::dto::response::supplier_list_response::SupplierListResponse;
use crate::features::partners::suppliers::domain::entity::supplier::Supplier;

pub struct SupplierMapper;

impl SupplierMapper {
    pub fn to_list(supplier: &Supplier, has_purchases: bool) -> SupplierListResponse {
        SupplierListResponse {
            id: supplier.id.to_string(),
            code: supplier.code,
            legal_name: supplier.legal_name.clone(),
            alias: supplier.alias.clone(),
            kind: supplier.kind.as_str().to_owned(),
            rif: supplier.rif.clone(),
            credit_days: supplier.credit_days,
            credit_limit: decimal_json(&supplier.credit_limit),
            active: supplier.active,
            created_at: supplier.created_at.clone(),
            has_purchases,
        }
    }

    pub fn to_detail(supplier: &Supplier, deletable: bool) -> SupplierDetailResponse {
        SupplierDetailResponse {
            id: supplier.id.to_string(),
            code: supplier.code,
            legal_name: supplier.legal_name.clone(),
            alias: supplier.alias.clone(),
            kind: supplier.kind.as_str().to_owned(),
            rif: supplier.rif.clone(),
            credit_days: supplier.credit_days,
            credit_limit: decimal_json(&supplier.credit_limit),
            active: supplier.active,
            deletable,
            notes: supplier.notes.clone(),
            created_at: supplier.created_at.clone(),
            emails: emails(supplier),
            phones: phones(supplier),
            addresses: addresses(supplier),
        }
    }

    pub fn to_create(supplier: &Supplier) -> SupplierCreateResponse {
        SupplierCreateResponse {
            id: supplier.id.to_string(),
            code: supplier.code,
            legal_name: supplier.legal_name.clone(),
            alias: supplier.alias.clone(),
            kind: supplier.kind.as_str().to_owned(),
            rif: supplier.rif.clone(),
            credit_days: supplier.credit_days,
            credit_limit: decimal_json(&supplier.credit_limit),
        }
    }
}

fn emails(supplier: &Supplier) -> Vec<EmailResponse> {
    supplier
        .emails
        .iter()
        .map(|email| EmailResponse {
            id: email.id.to_string(),
            email: email.email.clone(),
        })
        .collect()
}

fn phones(supplier: &Supplier) -> Vec<PhoneResponse> {
    supplier
        .phones
        .iter()
        .map(|phone| PhoneResponse {
            id: phone.id.to_string(),
            phone: phone.phone.clone(),
        })
        .collect()
}

fn addresses(supplier: &Supplier) -> Vec<AddressResponse> {
    supplier
        .sorted_addresses()
        .into_iter()
        .map(|address| AddressResponse {
            id: address.id.to_string(),
            address: address.address,
            billing: address.billing,
            active: address.active,
        })
        .collect()
}
