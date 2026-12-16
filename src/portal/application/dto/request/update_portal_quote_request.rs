use super::create_portal_quote_request::PortalQuoteLineRequest;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePortalQuoteRequest {
    pub expiry_date: Option<String>,
    pub notes: Option<String>,
    pub lines: Option<Vec<PortalQuoteLineRequest>>,
}
