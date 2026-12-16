use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteWarehouseResponse {
    pub id: String,
    pub name: String,
    pub location: String,
}
