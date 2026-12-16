use laravel::http::client::Attachment;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::auth::{admin_id, admin_token, operator_token};
use crate::support::fixtures::unique_name;

const OPERATOR_ROLE_ID: &str = "19d7455a-2972-3fa1-9e65-bb41a3c313af";
const SALES_DEPARTMENT_ID: &str = "8da2543a-f781-3c76-a02d-eb5ee12fe7cd";

async fn create_user(app: &Application) -> String {
    let response = app
        .post("/api/users")
        .token(admin_token())
        .json(json!({
            "email": format!("photo-{}@example.com", Uuid::new_v4()),
            "userName": unique_name("photo-user"),
            "password": "SecurePass123!",
            "firstName": "Photo",
            "lastName": "User",
            "roleId": OPERATOR_ROLE_ID,
            "departmentId": SALES_DEPARTMENT_ID
        }))
        .await;
    response.assert_created();
    response.json()["id"].as_str().expect("id").to_owned()
}

#[laravel::test]
async fn requires_authentication_for_own_photo_endpoints(app: Application) {
    app.get("/api/auth/profile/photo").await.assert_unauthorized();
    app.post("/api/auth/profile/photo")
        .attach("file", Attachment::from_data(b"image".to_vec(), "avatar.png"))
        .await
        .assert_unauthorized();
    app.delete("/api/auth/profile/photo").await.assert_unauthorized();
}

#[laravel::test]
async fn own_photo_returns_not_found_until_uploaded(app: Application) {
    app.get("/api/auth/profile/photo")
        .token(operator_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn uploads_reads_and_deletes_own_photo(app: Application) {
    let content = b"fake-png-bytes".to_vec();
    let upload = app
        .post("/api/auth/profile/photo")
        .token(admin_token())
        .attach("file", Attachment::from_data(content.clone(), "avatar.png"))
        .await;
    upload
        .assert_ok()
        .assert_json_path("id", admin_id().to_string())
        .assert_json_path("photoPath", format!("users/{}.png", admin_id()));

    app.assert_database_has(
        "users",
        json!({ "id": admin_id().to_string(), "photo_path": format!("users/{}.png", admin_id()) }),
    )
    .await;

    let photo = app.get("/api/auth/profile/photo").token(admin_token()).await;
    photo
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "no-store")
        .assert_header("x-content-type-options", "nosniff");
    assert_eq!(photo.text(), "fake-png-bytes");

    app.delete("/api/auth/profile/photo")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("photoPath", serde_json::Value::Null);
    app.assert_database_has("users", json!({ "id": admin_id().to_string(), "photo_path": null }))
        .await;

    app.get("/api/auth/profile/photo")
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn upload_own_photo_rejects_missing_or_empty_file(app: Application) {
    app.post("/api/auth/profile/photo")
        .token(operator_token())
        .await
        .assert_bad_request();

    app.post("/api/auth/profile/photo")
        .token(operator_token())
        .attach("file", Attachment::from_data(Vec::<u8>::new(), "empty.png"))
        .await
        .assert_bad_request();
}

#[laravel::test]
async fn user_photo_endpoints_enforce_permissions_and_manage_photo(app: Application) {
    let id = create_user(&app).await;
    let content = b"user-photo".to_vec();

    app.get(&format!("/api/users/{id}/photo"))
        .token(operator_token())
        .await
        .assert_forbidden();
    app.post(&format!("/api/users/{id}/photo"))
        .token(operator_token())
        .attach("file", Attachment::from_data(content.clone(), "avatar.png"))
        .await
        .assert_forbidden();
    app.delete(&format!("/api/users/{id}/photo"))
        .token(operator_token())
        .await
        .assert_forbidden();

    app.get(&format!("/api/users/{id}/photo"))
        .token(admin_token())
        .await
        .assert_not_found();

    app.post(&format!("/api/users/{id}/photo"))
        .token(admin_token())
        .attach("file", Attachment::from_data(content.clone(), "avatar.png"))
        .await
        .assert_ok()
        .assert_json_path("id", &id)
        .assert_json_path("photoPath", format!("users/{id}.png"));
    app.assert_database_has("users", json!({ "id": id, "photo_path": format!("users/{id}.png") }))
        .await;

    let photo = app.get(&format!("/api/users/{id}/photo")).token(admin_token()).await;
    photo
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "no-store");
    assert_eq!(photo.text(), "user-photo");

    app.delete(&format!("/api/users/{id}/photo"))
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("photoPath", serde_json::Value::Null);
    app.assert_database_has("users", json!({ "id": id, "photo_path": null }))
        .await;

    app.get(&format!("/api/users/{id}/photo"))
        .token(admin_token())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn user_photo_rejects_invalid_and_missing_ids(app: Application) {
    app.get("/api/users/not-a-uuid/photo")
        .token(admin_token())
        .await
        .assert_bad_request();
    app.post("/api/users/not-a-uuid/photo")
        .token(admin_token())
        .attach("file", Attachment::from_data(b"image".to_vec(), "avatar.png"))
        .await
        .assert_bad_request();
    app.delete("/api/users/not-a-uuid/photo")
        .token(admin_token())
        .await
        .assert_bad_request();

    app.get(&format!("/api/users/{}/photo", Uuid::new_v4()))
        .token(admin_token())
        .await
        .assert_not_found();
}
