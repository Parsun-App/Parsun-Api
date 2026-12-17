use laravel::numeric::Decimal;

use crate::features::partners::suppliers::application::dto::request::address_request::AddressRequest;
use crate::features::partners::suppliers::application::dto::request::email_request::EmailRequest;
use crate::features::partners::suppliers::application::dto::request::phone_request::PhoneRequest;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSupplierRequest {
    pub legal_name: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub rif: Option<String>,
    pub alias: Option<String>,
    pub credit_days: Option<i32>,
    pub credit_limit: Option<Decimal>,
    pub active: Option<bool>,
    pub notes: Option<String>,
    pub emails: Option<Vec<EmailRequest>>,
    pub phones: Option<Vec<PhoneRequest>>,
    pub addresses: Option<Vec<AddressRequest>>,
}
