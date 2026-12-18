use app::features::catalog::products::reporting::application::dto::response::CommercialCatalogResponse;
use app::features::catalog::products::reporting::application::ports::r#out::commercial_catalog_pdf_port::CommercialCatalogPdfPort;
use app::features::catalog::products::reporting::application::ports::r#out::media_gateway::MediaGateway;
use app::features::catalog::products::reporting::domain::ReportError;
use app::features::catalog::products::reporting::infrastructure::pdf::CommercialCatalogPdfGenerator;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use uuid::Uuid;

use crate::support::pdf::pdf_text;

#[derive(Clone, Default)]
struct FakeMedia {
    bytes: Option<Vec<u8>>,
}

impl MediaGateway for FakeMedia {
    async fn load(&self, _path: &str) -> Result<Vec<u8>, ReportError> {
        self.bytes
            .clone()
            .ok_or_else(|| ReportError::Infrastructure("missing image".into()))
    }
}

fn item(category: &str, name: &str, sku: &str, price: Option<&str>) -> CommercialCatalogResponse {
    CommercialCatalogResponse {
        product_id: Uuid::new_v4(),
        product_name: name.to_owned(),
        sku: sku.to_owned(),
        description: Some("Product description".into()),
        photo: Some("products/photo.png".into()),
        category_id: Uuid::new_v4(),
        category_name: category.to_owned(),
        base_unit: "UNIT".into(),
        price: price.map(|value| value.parse::<Decimal>().expect("decimal")),
        price_type_name: Some("Detal".into()),
        stock: None,
    }
}

#[laravel::test]
async fn renders_commercial_catalog_pdf_with_groups_and_prices(_app: Application) {
    let generator = CommercialCatalogPdfGenerator::new(FakeMedia::default());
    let items = vec![
        item("Alimentos", "Harina", "HA-1", Some("12.5")),
        item("Bebidas", "Jugo", "JU-1", None),
    ];

    let bytes = generator.generate_pdf(&items).await.expect("pdf");
    assert!(bytes.starts_with(b"%PDF-"));
    let text = pdf_text(&bytes);
    assert!(text.contains("logo Comercial"));
    assert!(text.contains("Alimentos"));
    assert!(text.contains("Bebidas"));
    assert!(text.contains("Harina"));
    assert!(text.contains("HA-1"));
    assert!(text.contains("12,50"));
    assert!(text.contains("Jugo"));
    assert!(text.contains("JU-1"));
    assert!(text.contains("Product description"));
    assert!(text.contains("Detal"));
    assert!(text.contains("Sin imagen") || text.contains("sin imagen"));
}

#[laravel::test]
async fn renders_missing_image_placeholder_when_media_fails(_app: Application) {
    let generator = CommercialCatalogPdfGenerator::new(FakeMedia::default());
    let bytes = generator
        .generate_pdf(&[item("Alimentos", "Rice", "R-1", None)])
        .await
        .expect("pdf");
    let text = pdf_text(&bytes);
    assert!(text.contains("Rice"));
    assert!(text.contains("Sin imagen") || text.contains("sin imagen"));
}

#[laravel::test]
async fn paginates_many_catalog_items(_app: Application) {
    let generator = CommercialCatalogPdfGenerator::new(FakeMedia::default());
    let items = (0..12)
        .map(|index| item("Alimentos", &format!("Product {index}"), &format!("SKU-{index}"), None))
        .collect::<Vec<_>>();
    let bytes = generator.generate_pdf(&items).await.expect("pdf");
    let text = pdf_text(&bytes);
    assert!(text.contains("Product 0"));
    assert!(text.contains("Product 11"));
    assert!(text.contains("gina 2"));
}

#[laravel::test]
async fn renders_stock_line_only_when_show_stock_provided_it(_app: Application) {
    let generator = CommercialCatalogPdfGenerator::new(FakeMedia::default());
    let mut with_stock = item("Alimentos", "Harina", "HA-1", Some("12.5"));
    with_stock.stock = Some(5.0);
    let bytes = generator.generate_pdf(&[with_stock]).await.expect("pdf");
    let text = pdf_text(&bytes);
    assert!(text.contains("Stock: "));
    assert!(text.contains("5,00"));
    assert!(!text.contains("(u)"));

    let bytes = generator
        .generate_pdf(&[item("Alimentos", "Harina", "HA-1", Some("12.5"))])
        .await
        .expect("pdf");
    assert!(!pdf_text(&bytes).contains("Stock: "));
}

#[laravel::test]
async fn references_product_images_at_their_actual_pdf_object_ids(_app: Application) {
    let logo_bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src/shared/infrastructure/report/parsun-logo.png"),
    )
    .expect("logo fixture");
    let generator = CommercialCatalogPdfGenerator::new(FakeMedia {
        bytes: Some(logo_bytes),
    });
    let bytes = generator
        .generate_pdf(&[item("Alimentos", "Rice", "R-1", Some("12.50"))])
        .await
        .expect("pdf");
    let pdf = String::from_utf8_lossy(&bytes);
    assert!(pdf.contains("/Logo 7 0 R"));
    assert!(pdf.contains("/Img2 9 0 R"));
    assert!(pdf.contains("9 0 obj"));
}
