use app::features::platform::auth::user::application::exceptions::UserError;
use app::features::platform::auth::user::application::update::request::update_user_request::UpdateUserRequest;
use app::features::platform::auth::user::application::update::use_case::update_user_use_case::execute;
use app::features::platform::auth::user::domain::entity::user::User;
use app::features::platform::auth::user::domain::repository::user_repository::UserRepository;
use uuid::Uuid;

#[derive(Default)]
struct FakeUserRepository;

impl UserRepository for FakeUserRepository {
    async fn find_by_id(&self, _id: Uuid) -> laravel::Result<Option<User>> {
        Ok(None)
    }
    async fn find_by_email(&self, _email: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }
    async fn exists_by_email(&self, _email: &str) -> laravel::Result<bool> {
        Ok(false)
    }
    async fn save(&self, _user: &User, _create: bool) -> laravel::Result<User> {
        Err(laravel::abort_with(500, "unexpected save"))
    }
    async fn delete(&self, _id: Uuid) -> laravel::Result<()> {
        Ok(())
    }
    async fn has_associated_records(&self, _id: Uuid) -> laravel::Result<bool> {
        Ok(false)
    }
    async fn find_ids_with_associated_records(&self, _ids: &[Uuid]) -> laravel::Result<Vec<Uuid>> {
        Ok(vec![])
    }
    async fn find_all_with_filters(
        &self,
        _search: Option<&str>,
        _role_id: Option<Uuid>,
        _active: Option<bool>,
        _exclude_id: Option<Uuid>,
        _page: i64,
        _size: i64,
        _order_by: &str,
        _order_dir: &str,
    ) -> laravel::Result<(Vec<User>, i64)> {
        Ok((vec![], 0))
    }
    async fn update_photo(&self, _id: Uuid, _photo_path: Option<&str>) -> laravel::Result<()> {
        Ok(())
    }
}

fn request() -> UpdateUserRequest {
    UpdateUserRequest {
        user_name: Some("operator".into()),
        first_name: Some("Sales".into()),
        last_name: Some("Operator".into()),
        address: None,
        phone: None,
        role_id: Some(Uuid::parse_str("19d7455a-2972-3fa1-9e65-bb41a3c313af").expect("uuid")),
        department_id: Some(Uuid::parse_str("8da2543a-f781-3c76-a02d-eb5ee12fe7cd").expect("uuid")),
        active: Some(true),
        email_verified: None,
        language: Some("es".into()),
    }
}

async fn expect_validation(request: UpdateUserRequest) {
    let error = execute(&FakeUserRepository, Uuid::new_v4(), Uuid::new_v4(), request)
        .await
        .expect_err("invalid");
    assert!(matches!(error, UserError::Validation(_)), "got {error:?}");
}

#[tokio::test]
async fn rejects_invalid_language_and_user_name() {
    let mut req = request();
    req.language = Some("fr".into());
    expect_validation(req).await;

    let mut req = request();
    req.user_name = Some("a".into());
    expect_validation(req).await;
}

#[tokio::test]
async fn rejects_invalid_profile() {
    let mut req = request();
    req.last_name = Some(" ".into());
    expect_validation(req).await;
}

#[tokio::test]
async fn requires_role_and_department() {
    let mut req = request();
    req.role_id = None;
    expect_validation(req).await;

    let mut req = request();
    req.department_id = None;
    expect_validation(req).await;
}
