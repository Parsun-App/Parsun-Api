use app::features::portal::application::domain::entity::RefreshToken;
use app::features::portal::application::dto::request::RefreshTokenRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::RefreshTokenUseCase;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_customer};

#[laravel::test]
async fn rejects_missing_unknown_and_revoked_refresh_tokens(_app: Application) {
    let repo = FakePortalRepository::new();
    let use_case = RefreshTokenUseCase::new(repo.clone());
    let error = use_case
        .execute(RefreshTokenRequest { refresh_token: None })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));

    let error = use_case
        .execute(RefreshTokenRequest {
            refresh_token: Some("missing".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));

    repo.state.borrow_mut().refresh_tokens.push((
        "revoked".into(),
        RefreshToken {
            subject_id: Uuid::new_v4(),
            subject_type: "CUSTOMER".into(),
            valid: false,
        },
    ));
    let error = use_case
        .execute(RefreshTokenRequest {
            refresh_token: Some("revoked".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));
}

#[laravel::test]
async fn rotates_valid_refresh_token(app: Application) {
    let repo = FakePortalRepository::new();
    let customer = sample_customer(Uuid::new_v4(), "J-44444444-4", Some("hash".into()));
    let customer_id = customer.id;
    repo.state.borrow_mut().customers.push(customer);
    repo.state.borrow_mut().refresh_tokens.push((
        "valid-token".into(),
        RefreshToken {
            subject_id: customer_id,
            subject_type: "CUSTOMER".into(),
            valid: true,
        },
    ));

    let response = RefreshTokenUseCase::new(repo.clone())
        .execute(RefreshTokenRequest {
            refresh_token: Some("valid-token".into()),
        })
        .await
        .unwrap();
    assert_eq!(response.token_type, "Bearer");
    assert_eq!(response.entity.unwrap().role, "PORTAL_CUSTOMER");
    assert_ne!(response.refresh_token, "valid-token");
    assert!(
        !repo
            .state
            .borrow()
            .refresh_tokens
            .iter()
            .find(|(t, _)| t == "valid-token")
            .unwrap()
            .1
            .valid
    );
}

#[laravel::test]
async fn rejects_non_customer_subject_type(app: Application) {
    let repo = FakePortalRepository::new();
    repo.state.borrow_mut().refresh_tokens.push((
        "admin-token".into(),
        RefreshToken {
            subject_id: Uuid::new_v4(),
            subject_type: "USER".into(),
            valid: true,
        },
    ));
    let error = RefreshTokenUseCase::new(repo)
        .execute(RefreshTokenRequest {
            refresh_token: Some("admin-token".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));
}
