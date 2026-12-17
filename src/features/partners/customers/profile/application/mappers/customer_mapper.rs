use crate::shared::infrastructure::numeric::decimal_json;
use crate::features::partners::customers::profile::application::dto::response::address_response::AddressResponse;
use crate::features::partners::customers::profile::application::dto::response::customer_detail_response::CustomerDetailResponse;
use crate::features::partners::customers::profile::application::dto::response::customer_list_response::CustomerListResponse;
use crate::features::partners::customers::profile::application::dto::response::email_response::EmailResponse;
use crate::features::partners::customers::profile::application::dto::response::phone_response::PhoneResponse;
use crate::features::partners::customers::profile::application::register::response::customer_create_response::CustomerCreateResponse;
use crate::features::partners::customers::profile::domain::entity::customer::Customer;

pub struct CustomerMapper;

impl CustomerMapper {
    pub fn to_list(customer: &Customer, deletable: bool) -> CustomerListResponse {
        CustomerListResponse {
            id: customer.id.to_string(),
            code: customer.code,
            alias: customer.alias.clone(),
            legal_name: customer.legal_name.clone(),
            rif: customer.rif.clone(),
            kind: customer.kind.as_str().to_owned(),
            active: customer.active,
            payment_type: customer.payment_type().to_owned(),
            deletable,
            portal_access: customer.portal_access,
        }
    }

    pub fn to_detail(customer: &Customer, deletable: bool) -> CustomerDetailResponse {
        CustomerDetailResponse {
            id: customer.id.to_string(),
            code: customer.code,
            legal_name: customer.legal_name.clone(),
            kind: customer.kind.as_str().to_owned(),
            rif: customer.rif.clone(),
            alias: customer.alias.clone(),
            credit_days: customer.credit_days,
            credit_limit: decimal_json(&customer.credit_limit),
            active: customer.active,
            payment_type: customer.payment_type().to_owned(),
            created_at: customer.created_at.clone(),
            emails: emails(customer),
            phones: phones(customer),
            addresses: addresses(customer),
            notes: customer.notes.clone(),
            price_type_id: customer.price_type_id,
            deletable,
            portal_access: customer.portal_access,
        }
    }

    pub fn to_create(customer: &Customer) -> CustomerCreateResponse {
        CustomerCreateResponse {
            id: customer.id.to_string(),
            code: customer.code,
            legal_name: customer.legal_name.clone(),
            kind: customer.kind.as_str().to_owned(),
            rif: customer.rif.clone(),
            alias: customer.alias.clone(),
            credit_days: customer.credit_days,
            credit_limit: decimal_json(&customer.credit_limit),
            active: customer.active,
            payment_type: customer.payment_type().to_owned(),
            created_at: customer.created_at.clone(),
            emails: emails(customer),
            phones: phones(customer),
            addresses: addresses(customer),
            notes: customer.notes.clone(),
            price_type_id: customer.price_type_id,
            portal_access: customer.portal_access,
        }
    }
}

fn emails(customer: &Customer) -> Vec<EmailResponse> {
    customer
        .emails
        .iter()
        .map(|email| EmailResponse {
            id: email.id.to_string(),
            customer_id: email.customer_id.to_string(),
            email: email.email.clone(),
        })
        .collect()
}

fn phones(customer: &Customer) -> Vec<PhoneResponse> {
    customer
        .phones
        .iter()
        .map(|phone| PhoneResponse {
            id: phone.id.to_string(),
            customer_id: phone.customer_id.to_string(),
            phone: phone.phone.clone(),
        })
        .collect()
}

fn addresses(customer: &Customer) -> Vec<AddressResponse> {
    customer
        .sorted_addresses()
        .into_iter()
        .map(|address| AddressResponse {
            id: address.id.to_string(),
            customer_id: address.customer_id.to_string(),
            address: address.address,
            billing: address.billing,
            active: address.active,
        })
        .collect()
}
