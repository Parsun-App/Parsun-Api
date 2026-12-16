use serde::Serialize;

use super::CustomerSummaryResponse;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortalAuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub customer: CustomerSummaryResponse,
}
