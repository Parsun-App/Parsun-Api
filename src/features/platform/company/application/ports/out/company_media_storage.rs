#[allow(async_fn_in_trait)]
pub trait CompanyMediaStorage {
    async fn store(&self, bytes: &[u8]) -> laravel::Result<String>;
    async fn load(&self, path: &str) -> Option<Vec<u8>>;
    async fn delete(&self, path: Option<&str>);
}
