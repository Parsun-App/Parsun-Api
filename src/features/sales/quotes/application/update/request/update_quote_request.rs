use crate::features::sales::quotes::application::create::request::create_quote_request::QuoteLineRequest;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateQuoteRequest {
    pub expiry_date: Option<String>,
    pub notes: Option<String>,
    pub lines: Option<Vec<QuoteLineRequest>>,
}
