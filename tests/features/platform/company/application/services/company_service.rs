use std::sync::{Arc, Mutex};

use app::features::platform::company::application::dto::request::company_request::{AddressRequest, CompanyRequest};
use app::features::platform::company::application::exceptions::CompanyError;
use app::features::platform::company::application::ports::out::company_media_storage::CompanyMediaStorage;
use app::features::platform::company::application::services::company_service;
use app::features::platform::company::domain::entity::company::{Address, Company, INSTALLATION_ID};
use app::features::platform::company::domain::repository::company_repository::CompanyRepository;

#[derive(Clone)]
struct FakeCompanyRepository {
    company: Arc<Mutex<Company>>,
    save_count: Arc<Mutex<usize>>,
}

impl FakeCompanyRepository {
    fn with(company: Company) -> Self {
        Self {
            company: Arc::new(Mutex::new(company)),
            save_count: Arc::new(Mutex::new(0)),
        }
    }

    fn current(&self) -> Company {
        self.company.lock().expect("lock").clone()
    }

    fn save_count(&self) -> usize {
        *self.save_count.lock().expect("lock")
    }
}

impl CompanyRepository for FakeCompanyRepository {
    async fn find(&self) -> laravel::Result<Company> {
        Ok(self.current())
    }

    async fn lock(&self) -> laravel::Result<Company> {
        Ok(self.current())
    }

    async fn save(&self, company: &Company) -> laravel::Result<()> {
        *self.company.lock().expect("lock") = company.clone();
        *self.save_count.lock().expect("lock") += 1;
        Ok(())
    }
}

#[derive(Clone, Default)]
struct FakeStorage {
    stored: Arc<Mutex<Vec<Vec<u8>>>>,
    files: Arc<Mutex<std::collections::HashMap<String, Vec<u8>>>>,
    deleted: Arc<Mutex<Vec<String>>>,
}

impl CompanyMediaStorage for FakeStorage {
    async fn store(&self, bytes: &[u8]) -> laravel::Result<String> {
        let next = {
            let mut stored = self.stored.lock().expect("lock");
            stored.push(bytes.to_vec());
            stored.len()
        };
        let path = format!("company/file-{next}.png");
        self.files.lock().expect("lock").insert(path.clone(), bytes.to_vec());
        Ok(path)
    }

    async fn load(&self, path: &str) -> Option<Vec<u8>> {
        self.files.lock().expect("lock").get(path).cloned()
    }

    async fn delete(&self, path: Option<&str>) {
        if let Some(path) = path {
            self.deleted.lock().expect("lock").push(path.to_owned());
            self.files.lock().expect("lock").remove(path);
        }
    }
}

fn seeded_company(logo: Option<&str>, pdf_logo: Option<&str>) -> Company {
    Company {
        id: INSTALLATION_ID,
        legal_name: "Old Company".to_owned(),
        trade_name: None,
        tax_id: None,
        email: None,
        phone: None,
        website: None,
        address: Address {
            street: None,
            city: None,
            region: None,
            country: None,
            postal_code: None,
        },
        logo_path: logo.map(str::to_owned),
        pdf_logo_path: pdf_logo.map(str::to_owned),
    }
}

fn request(legal: Option<&str>, address: Option<AddressRequest>) -> CompanyRequest {
    CompanyRequest {
        legal_name: legal.map(str::to_owned),
        trade_name: Some("   ".to_owned()),
        tax_id: Some(" B123 ".to_owned()),
        email: None,
        phone: None,
        website: None,
        address,
    }
}

fn address() -> AddressRequest {
    AddressRequest {
        street: Some(" Street ".to_owned()),
        city: None,
        region: None,
        country: Some(" Spain ".to_owned()),
        postal_code: Some("28001".to_owned()),
    }
}

#[tokio::test]
async fn update_trims_fields_and_preserves_logos() {
    let repository = FakeCompanyRepository::with(seeded_company(Some("company/logo.png"), Some("company/pdf.png")));

    let updated = company_service::update(&repository, request(Some("  New Company  "), Some(address())))
        .await
        .expect("updated");

    assert_eq!(updated.id, INSTALLATION_ID);
    assert_eq!(updated.legal_name, "New Company");
    assert_eq!(updated.trade_name, None);
    assert_eq!(updated.tax_id.as_deref(), Some("B123"));
    assert_eq!(updated.address.street.as_deref(), Some("Street"));
    assert_eq!(updated.address.city, None);
    assert_eq!(updated.logo_path.as_deref(), Some("company/logo.png"));
    assert_eq!(updated.pdf_logo_path.as_deref(), Some("company/pdf.png"));
    assert_eq!(repository.save_count(), 1);
    assert_eq!(repository.current().legal_name, "New Company");
}

#[tokio::test]
async fn update_rejects_missing_or_invalid_fields() {
    let repository = FakeCompanyRepository::with(seeded_company(None, None));

    let missing_legal = company_service::update(&repository, request(Some("  "), Some(address())))
        .await
        .expect_err("legal required");
    assert!(matches!(missing_legal, CompanyError::Validation(message) if message.contains("Legal name")));

    let missing_address = company_service::update(&repository, request(Some("Company"), None))
        .await
        .expect_err("address required");
    assert!(matches!(missing_address, CompanyError::Validation(message) if message.contains("Address")));

    let mut invalid_email = request(Some("Company"), Some(address()));
    invalid_email.email = Some("not-an-email".to_owned());
    let error = company_service::update(&repository, invalid_email)
        .await
        .expect_err("invalid email");
    assert!(matches!(error, CompanyError::Validation(message) if message.contains("email")));

    let mut invalid_website = request(Some("Company"), Some(address()));
    invalid_website.website = Some("ftp://example.com".to_owned());
    let error = company_service::update(&repository, invalid_website)
        .await
        .expect_err("invalid website");
    assert!(matches!(error, CompanyError::Validation(message) if message.contains("Website")));

    let mut invalid_phone = request(Some("Company"), Some(address()));
    invalid_phone.phone = Some("1".repeat(41));
    let error = company_service::update(&repository, invalid_phone)
        .await
        .expect_err("too long phone");
    assert!(matches!(error, CompanyError::Validation(_)));
    assert_eq!(repository.save_count(), 0);
}

#[tokio::test]
async fn upload_and_delete_logo_persist_and_cleanup() {
    let repository = FakeCompanyRepository::with(seeded_company(None, Some("company/pdf.png")));
    let storage = FakeStorage::default();

    let uploaded = company_service::upload_logo(&repository, &storage, &[1, 2, 3])
        .await
        .expect("uploaded");
    assert_eq!(uploaded.logo_path.as_deref(), Some("company/file-1.png"));
    assert_eq!(uploaded.pdf_logo_path.as_deref(), Some("company/pdf.png"));
    assert_eq!(
        company_service::logo(&repository, &storage).await.expect("logo"),
        Some(vec![1, 2, 3])
    );

    let deleted = company_service::delete_logo(&repository, &storage)
        .await
        .expect("deleted");
    assert_eq!(deleted.logo_path, None);
    assert_eq!(deleted.pdf_logo_path.as_deref(), Some("company/pdf.png"));
    assert_eq!(
        storage.deleted.lock().expect("lock").as_slice(),
        &["company/file-1.png".to_owned()]
    );
    assert_eq!(company_service::logo(&repository, &storage).await.expect("logo"), None);
}

#[tokio::test]
async fn upload_and_delete_pdf_logo_keeps_logo_independent() {
    let repository = FakeCompanyRepository::with(seeded_company(Some("company/logo.png"), None));
    let storage = FakeStorage::default();

    let uploaded = company_service::upload_pdf_logo(&repository, &storage, &[9, 8])
        .await
        .expect("uploaded");
    assert_eq!(uploaded.logo_path.as_deref(), Some("company/logo.png"));
    assert_eq!(uploaded.pdf_logo_path.as_deref(), Some("company/file-1.png"));
    assert_eq!(
        company_service::pdf_logo(&repository, &storage)
            .await
            .expect("pdf logo"),
        Some(vec![9, 8])
    );

    let deleted = company_service::delete_pdf_logo(&repository, &storage)
        .await
        .expect("deleted");
    assert_eq!(deleted.logo_path.as_deref(), Some("company/logo.png"));
    assert_eq!(deleted.pdf_logo_path, None);
    assert_eq!(
        storage.deleted.lock().expect("lock").as_slice(),
        &["company/file-1.png".to_owned()]
    );
}

#[tokio::test]
async fn find_returns_current_company() {
    let repository = FakeCompanyRepository::with(seeded_company(None, None));
    let company = company_service::find(&repository).await.expect("found");
    assert_eq!(company.legal_name, "Old Company");
}
