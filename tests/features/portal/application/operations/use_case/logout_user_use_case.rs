use app::features::portal::application::domain::entity::RefreshToken;
use app::features::portal::application::dto::request::LogoutRequest;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use app::features::portal::application::operations::use_case::LogoutUserUseCase;
use uuid::Uuid;

use crate::application::domain::repository::portal_repository::FakePortalRepository;

#[tokio::test]
async fn validates_and_revokes_refresh_token() {
    let repo = FakePortalRepository::new();
    let use_case = LogoutUserUseCase::new(repo.clone());
    assert!(matches!(
        use_case
            .execute(LogoutRequest {
                refresh_token: Some(" ".into())
            })
            .await,
        Err(PortalError::Validation(_))
    ));
    assert!(matches!(
        use_case
            .execute(LogoutRequest {
                refresh_token: Some("missing".into())
            })
            .await,
        Err(PortalError::Unauthorized(_))
    ));

    repo.state.borrow_mut().refresh_tokens.push((
        "token".into(),
        RefreshToken {
            subject_id: Uuid::new_v4(),
            subject_type: "CUSTOMER".into(),
            valid: true,
        },
    ));
    use_case
        .execute(LogoutRequest {
            refresh_token: Some("token".into()),
        })
        .await
        .unwrap();
    assert!(!repo.state.borrow().refresh_tokens[0].1.valid);
}
