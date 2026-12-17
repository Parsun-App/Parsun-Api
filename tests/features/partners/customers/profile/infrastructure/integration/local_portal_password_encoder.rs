use app::features::partners::customers::profile::infrastructure::integration::local_portal_password_encoder::LocalPortalPasswordEncoder;
use laravel::testing::prelude::*;

#[laravel::test]
async fn encodes_password_as_bcrypt_hash(_app: Application) {
    let hash = LocalPortalPasswordEncoder::encode("secret123").await.expect("encoded");
    assert_ne!(hash, "secret123");
    assert!(hash.starts_with("$2"));
    assert!(laravel::hash::check("secret123", &hash).await);
    assert!(!laravel::hash::check("wrong", &hash).await);
}
