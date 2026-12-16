use app::config::services::AuthSettings;
use laravel::testing::prelude::*;

#[laravel::test]
async fn loads_auth_settings_from_environment(_app: Application) {
    let settings = laravel::config().section::<AuthSettings>().clone();

    assert!(!settings.jwt_secret.is_empty());
    assert_eq!(settings.access_token_expiration, 900_000);
    assert_eq!(settings.refresh_token_expiration, 604_800_000);
}
