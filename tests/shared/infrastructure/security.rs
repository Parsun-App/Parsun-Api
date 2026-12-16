use app::shared::infrastructure::security::{decode_access_token, issue_access_token};
use laravel::testing::prelude::*;
use uuid::Uuid;

#[laravel::test]
async fn issues_and_decodes_access_token(_app: Application) {
    let id = Uuid::new_v4();
    let (token, expires_in) = issue_access_token(id, "user@example.com", "OPERATOR").expect("token");

    assert!(expires_in > 0);
    let user = decode_access_token(&token).expect("decoded");
    assert_eq!(user.id, id);
    assert_eq!(user.email, "user@example.com");
    assert_eq!(user.role, "OPERATOR");
}

#[laravel::test]
async fn rejects_malformed_access_token(_app: Application) {
    assert!(decode_access_token("not-a-jwt").is_err());
    assert!(decode_access_token("").is_err());
}
