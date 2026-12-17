use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::partners::customers::profile::application::dto::request::address_request::AddressRequest;
use crate::features::partners::customers::profile::application::dto::request::email_request::EmailRequest;
use crate::features::partners::customers::profile::application::dto::request::phone_request::PhoneRequest;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateCustomerRequest {
    pub legal_name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub rif: Option<String>,
    pub alias: Option<String>,
    pub credit_days: Option<i32>,
    pub credit_limit: Option<Decimal>,
    pub active: Option<bool>,
    pub portal_access: Option<bool>,
    pub emails: Option<Vec<EmailRequest>>,
    pub phones: Option<Vec<PhoneRequest>>,
    pub addresses: Option<Vec<AddressRequest>>,
    pub warehouse_ids: Option<Vec<Uuid>>,
    pub notes: Option<String>,
    pub price_type_id: Option<Uuid>,
}
