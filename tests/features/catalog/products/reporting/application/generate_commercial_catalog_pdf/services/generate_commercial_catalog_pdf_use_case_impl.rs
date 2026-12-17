use std::sync::{Arc, Mutex};

use app::features::catalog::products::reporting::application::dto::query::model::CommercialCatalogQuery;
use app::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use app::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::services::GenerateCommercialCatalogPdfUseCaseImpl;
use app::features::catalog::products::reporting::application::generate_commercial_catalog_pdf::use_case::GenerateCommercialCatalogPdfUseCase;
use app::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_pdf_port::CommercialCatalogPdfPort;
use app::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_repository_port::CommercialCatalogRepositoryPort;
use app::features::catalog::products::reporting::domain::ReportError;
use uuid::Uuid;

#[derive(Clone)]
struct FakeRepository {
    items: Vec<CommercialCatalogResponse>,
    fail: bool,
    calls: Arc<Mutex<Vec<CommercialCatalogQuery>>>,
}

impl FakeRepository {
    fn with(items: Vec<CommercialCatalogResponse>) -> Self {
        Self {
            items,
            fail: false,
            calls: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

impl CommercialCatalogRepositoryPort for FakeRepository {
    async fn find_catalog(
        &self,
        query: &CommercialCatalogQuery,
    ) -> Result<Vec<CommercialCatalogResponse>, ReportError> {
        self.calls.lock().expect("lock").push(CommercialCatalogQuery {
            search: query.search.clone(),
            category_id: query.category_id,
            category_ids: query.category_ids.clone(),
            warehouse_ids: query.warehouse_ids.clone(),
            show_stock: query.show_stock,
            price_type_id: query.price_type_id,
            active: query.active,
        });
        if self.fail {
            return Err(ReportError::Infrastructure("repository failed".into()));
        }
        Ok(self.items.clone())
    }
}

#[derive(Clone)]
struct FakePdf {
    bytes: Vec<u8>,
    received: Arc<Mutex<Vec<CommercialCatalogResponse>>>,
    fail: bool,
}

impl CommercialCatalogPdfPort for FakePdf {
    async fn generate_pdf(&self, items: &[CommercialCatalogResponse]) -> Result<Vec<u8>, ReportError> {
        self.received.lock().expect("lock").extend_from_slice(items);
        if self.fail {
            return Err(ReportError::Infrastructure("pdf failed".into()));
        }
        Ok(self.bytes.clone())
    }
}

fn item(name: &str) -> CommercialCatalogResponse {
    CommercialCatalogResponse {
        product_id: Uuid::new_v4(),
        product_name: name.to_owned(),
        sku: "SKU-1".into(),
        description: None,
        photo: None,
        category_id: Uuid::new_v4(),
        category_name: "Alimentos".into(),
        base_unit: "UNIT".into(),
        price: None,
        price_type_name: None,
        stock: None,
    }
}

#[tokio::test]
async fn delegates_query_to_repository_and_items_to_pdf_port() {
    let repository = FakeRepository::with(vec![item("Rice")]);
    let category_id = Uuid::new_v4();
    let price_type_id = Uuid::new_v4();
    let received = Arc::new(Mutex::new(Vec::new()));
    let pdf = FakePdf {
        bytes: b"%PDF-fake".to_vec(),
        received: received.clone(),
        fail: false,
    };
    let use_case = GenerateCommercialCatalogPdfUseCaseImpl::new(repository.clone(), pdf);

    let bytes = use_case
        .execute(CommercialCatalogQuery {
            search: Some("  Rice ".into()),
            category_id: Some(category_id),
            category_ids: None,
            warehouse_ids: None,
            show_stock: Some(true),
            price_type_id: Some(price_type_id),
            active: Some(true),
        })
        .await
        .expect("pdf");

    assert_eq!(bytes, b"%PDF-fake");
    let calls = repository.calls.lock().expect("lock");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].search.as_deref(), Some("  Rice "));
    assert_eq!(calls[0].category_id, Some(category_id));
    assert_eq!(calls[0].price_type_id, Some(price_type_id));
    assert_eq!(calls[0].show_stock, Some(true));
    assert_eq!(calls[0].active, Some(true));
    let items = received.lock().expect("lock");
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].product_name, "Rice");
}

#[tokio::test]
async fn propagates_repository_and_pdf_errors() {
    let mut repository = FakeRepository::with(vec![item("Rice")]);
    repository.fail = true;
    let pdf = FakePdf {
        bytes: Vec::new(),
        received: Arc::new(Mutex::new(Vec::new())),
        fail: false,
    };
    let use_case = GenerateCommercialCatalogPdfUseCaseImpl::new(repository, pdf);
    let error = use_case
        .execute(CommercialCatalogQuery {
            search: None,
            category_id: None,
            category_ids: None,
            warehouse_ids: None,
            show_stock: None,
            price_type_id: None,
            active: None,
        })
        .await
        .expect_err("repository error");
    assert!(matches!(error, ReportError::Infrastructure(_)));

    let repository = FakeRepository::with(vec![item("Rice")]);
    let pdf = FakePdf {
        bytes: Vec::new(),
        received: Arc::new(Mutex::new(Vec::new())),
        fail: true,
    };
    let use_case = GenerateCommercialCatalogPdfUseCaseImpl::new(repository, pdf);
    let error = use_case
        .execute(CommercialCatalogQuery {
            search: None,
            category_id: None,
            category_ids: None,
            warehouse_ids: None,
            show_stock: None,
            price_type_id: None,
            active: None,
        })
        .await
        .expect_err("pdf error");
    assert!(matches!(error, ReportError::Infrastructure(_)));
}
