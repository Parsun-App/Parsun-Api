use app::features::portal::application::dto::request::ChangeCustomerPasswordRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::ChangeCustomerPasswordUseCase;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::{FakePortalRepository, sample_customer};

#[laravel::test]
async fn validates_password_change_inputs(app: Application) {
    let repo = FakePortalRepository::new();
    let hash = laravel::hash::make("Current1!").await.unwrap().into_string();
    let customer = sample_customer(Uuid::new_v4(), "J-55555555-5", Some(hash));
    let id = customer.id;
    repo.state.borrow_mut().customers.push(customer);
    let use_case = ChangeCustomerPasswordUseCase::new(repo.clone());

    assert!(matches!(
        use_case
            .execute(
                id,
                ChangeCustomerPasswordRequest {
                    current_password: None,
                    new_password: Some("New123!".into())
                }
            )
            .await,
        Err(PortalError::Validation(_))
    ));
    assert!(matches!(
        use_case
            .execute(
                id,
                ChangeCustomerPasswordRequest {
                    current_password: Some("Current1!".into()),
                    new_password: None
                }
            )
            .await,
        Err(PortalError::Validation(_))
    ));
    assert!(matches!(
        use_case
            .execute(
                id,
                ChangeCustomerPasswordRequest {
                    current_password: Some("Wrong1!".into()),
                    new_password: Some("New123!".into())
                }
            )
            .await,
        Err(PortalError::Unauthorized(_))
    ));
    assert!(matches!(
        use_case
            .execute(
                id,
                ChangeCustomerPasswordRequest {
                    current_password: Some("Current1!".into()),
                    new_password: Some("weak".into())
                }
            )
            .await,
        Err(PortalError::Validation(_))
    ));
    let response = use_case
        .execute(
            id,
            ChangeCustomerPasswordRequest {
                current_password: Some("Current1!".into()),
                new_password: Some("NewPass1!".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(response.id, id);
    assert_eq!(repo.state.borrow().password_updates.len(), 1);
}
