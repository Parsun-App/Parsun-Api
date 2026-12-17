use app::features::platform::auth::user::application::exceptions::UserError;
use app::features::platform::auth::user::application::register::request::register_user_request::RegisterUserRequest;
use app::features::platform::auth::user::application::register::use_case::register_user_use_case::execute;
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

fn valid_request() -> RegisterUserRequest {
    RegisterUserRequest {
        email: Some("new.user@example.com".into()),
        user_name: Some("new-user".into()),
        password: Some("SecurePass123!".into()),
        first_name: Some("New".into()),
        last_name: Some("User".into()),
        address: None,
        phone: None,
        role_id: Some(Uuid::parse_str("19d7455a-2972-3fa1-9e65-bb41a3c313af").expect("uuid")),
        department_id: Some(Uuid::parse_str("8da2543a-f781-3c76-a02d-eb5ee12fe7cd").expect("uuid")),
        language: Some("es".into()),
    }
}

async fn expect_validation(request: RegisterUserRequest) {
    let error = execute(&FakeUserRepository, Uuid::new_v4(), request)
        .await
        .expect_err("invalid");
    assert!(matches!(error, UserError::Validation(_)), "got {error:?}");
}

#[tokio::test]
async fn rejects_invalid_language() {
    let mut request = valid_request();
    request.language = Some("fr".into());
    expect_validation(request).await;
}

#[tokio::test]
async fn rejects_invalid_profile_fields() {
    let mut request = valid_request();
    request.first_name = Some("  ".into());
    expect_validation(request).await;

    let mut request = valid_request();
    request.phone = Some("abc".into());
    expect_validation(request).await;
}

#[tokio::test]
async fn requires_role_and_department() {
    let mut request = valid_request();
    request.role_id = None;
    expect_validation(request).await;

    let mut request = valid_request();
    request.department_id = None;
    expect_validation(request).await;
}

#[tokio::test]
async fn rejects_invalid_email_and_user_name_and_password() {
    let mut request = valid_request();
    request.email = Some("invalid-email".into());
    expect_validation(request).await;

    let mut request = valid_request();
    request.user_name = Some("a".into());
    expect_validation(request).await;

    let mut request = valid_request();
    request.password = Some("weak".into());
    expect_validation(request).await;
}
