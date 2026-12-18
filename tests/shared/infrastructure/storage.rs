use laravel::storage;
use laravel::testing::prelude::*;

use crate::support::auth::admin_token;

#[test]
fn unique_path_preserves_directory_and_extension() {
    let path = app::shared::infrastructure::storage::unique_path("products/photo.png");
    assert!(path.starts_with("products/"));
    assert!(path.ends_with(".png"));
    let plain = app::shared::infrastructure::storage::unique_path("photo.jpg");
    assert!(!plain.contains('/'));
    assert!(plain.ends_with(".jpg"));
}

#[laravel::test]
async fn file_controller_serves_product_files_and_protects_other_paths(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("uploads")?;
    disk.put("products/photo.png", b"product-photo".to_vec()).await?;
    disk.put("vouchers/voucher.pdf", b"%PDF-1.4".to_vec()).await?;
    disk.put("users/avatar.png", b"user-photo".to_vec()).await?;

    app.get("/api/files/products/photo.png")
        .await
        .assert_ok()
        .assert_header("content-type", "image/png")
        .assert_header("cache-control", "private, no-store")
        .assert_header("x-content-type-options", "nosniff");
    assert_eq!(app.get("/api/files/products/photo.png").await.text(), "product-photo");

    app.get("/api/files/products/missing.png").await.assert_not_found();
    app.get("/api/files/users/avatar.png")
        .token(admin_token())
        .await
        .assert_not_found();
    app.get("/api/files/vouchers/voucher.pdf").await.assert_unauthorized();
    app.get("/api/files/vouchers/voucher.pdf")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_header("content-type", "application/pdf");
    Ok(())
}
