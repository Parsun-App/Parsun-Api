use laravel::db;

use crate::features::procurement::purchases::domain::exceptions::PurchaseError;
use crate::features::procurement::purchases::infrastructure::persistence::entities::purchase_number_sequence_entity::PurchaseNumberSequenceRow;

#[derive(Clone, Default)]
pub struct PostgresPurchaseNumberSequenceRepository;

impl PostgresPurchaseNumberSequenceRepository {
    pub fn new() -> Self {
        Self
    }

    pub async fn next_value_for_year(&self, year: i32) -> Result<i32, PurchaseError> {
        let row: Option<PurchaseNumberSequenceRow> = db::query!(
            "INSERT INTO purchase_number_sequence (year, next_value)
             VALUES ({year}, 1)
             ON CONFLICT (year) DO UPDATE
             SET next_value = purchase_number_sequence.next_value + 1
             RETURNING next_value"
        )
        .insert_returning_as()
        .await?;
        row.map(|row| row.next_value)
            .ok_or_else(|| PurchaseError::Infrastructure("Unable to fetch purchase sequence".into()))
    }
}
