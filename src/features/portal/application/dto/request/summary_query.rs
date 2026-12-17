use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PortalDocumentSummaryQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub status: Option<String>,
    pub product_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PaymentSummaryQuery {
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    #[serde(rename = "type")]
    pub payment_type: Option<String>,
    pub status: Option<String>,
}

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PendingCheckQuery {
    pub invoice_id: Option<Uuid>,
}
