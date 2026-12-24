use laravel::numeric::Decimal;

#[laravel::input]
#[validate(anyone)]
#[serde(rename_all = "camelCase")]
pub struct CreateManualBalanceRequest {
    pub amount: Option<Decimal>,
    pub notes: Option<String>,
    pub reference: Option<String>,
}
