use app::features::portal::application::domain::entity::Customer;
use app::features::portal::application::dto::request::PortalLoginRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::PortalLoginUseCase;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_customer};

#[laravel::test]
async fn validates_required_login_fields(_app: Application) {
    let use_case = PortalLoginUseCase::new(FakePortalRepository::new());
    let error = use_case
        .execute(PortalLoginRequest {
            rif: Some("  ".into()),
            password: Some("x".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));

    let error = use_case
        .execute(PortalLoginRequest {
            rif: Some("J-12345678-9".into()),
            password: None,
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Validation(_)));
}

#[laravel::test]
async fn rejects_unknown_disabled_and_wrong_password_accounts(app: Application) {
    let repo = FakePortalRepository::new();
    let use_case = PortalLoginUseCase::new(repo.clone());
    let error = use_case
        .execute(PortalLoginRequest {
            rif: Some("J-00000000-0".into()),
            password: Some("x".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));

    let mut disabled = sample_customer(Uuid::new_v4(), "J-11111111-1", None);
    disabled.portal_access = false;
    repo.state.borrow_mut().customers.push(disabled);
    let error = use_case
        .execute(PortalLoginRequest {
            rif: Some("J-11111111-1".into()),
            password: Some("x".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));

    let hash = laravel::hash::make("Secret123!").await.unwrap().into_string();
    let customer = sample_customer(Uuid::new_v4(), "J-22222222-2", Some(hash));
    repo.state.borrow_mut().customers.push(customer);
    let error = use_case
        .execute(PortalLoginRequest {
            rif: Some("J-22222222-2".into()),
            password: Some("Wrong123!".into()),
        })
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Unauthorized(_)));
}

#[laravel::test]
async fn logs_in_customer_and_stores_refresh_token(app: Application) {
    let repo = FakePortalRepository::new();
    let hash = laravel::hash::make("Secret123!").await.unwrap().into_string();
    let customer = sample_customer(Uuid::new_v4(), "J-33333333-3", Some(hash));
    let customer_id = customer.id;
    repo.state.borrow_mut().customers.push(customer);

    let response = PortalLoginUseCase::new(repo.clone())
        .execute(PortalLoginRequest {
            rif: Some("J-33333333-3".into()),
            password: Some("Secret123!".into()),
        })
        .await
        .unwrap();
    assert_eq!(response.customer.id, customer_id);
    assert!(!response.access_token.is_empty());
    assert!(!response.refresh_token.is_empty());
    assert!(!repo.state.borrow().refresh_tokens.is_empty());
}

#[test]
fn sample_disabled_helper_allows_matching_type() {
    let customer: Customer = sample_customer(Uuid::new_v4(), "J-1", None);
    assert_eq!(customer.rif, "J-1");
}
