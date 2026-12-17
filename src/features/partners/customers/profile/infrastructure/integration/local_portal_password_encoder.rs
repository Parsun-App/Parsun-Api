use crate::features::partners::customers::profile::domain::entity::customer::CustomerError;

pub struct LocalPortalPasswordEncoder;

impl LocalPortalPasswordEncoder {
    pub async fn encode(raw: &str) -> Result<String, CustomerError> {
        laravel::hash::make(raw)
            .await
            .map(|hash| hash.into_string())
            .map_err(|error| CustomerError::Infrastructure(error.to_string()))
    }
}
