use app::features::platform::company::domain::entity::company::{Address, Company, INSTALLATION_ID};
use app::features::platform::company::domain::repository::company_repository::CompanyRepository;
use app::features::platform::company::infrastructure::persistence::adapters::postgres_company_repository::PostgresCompanyRepository;
use laravel::testing::prelude::*;

#[laravel::test]
async fn finds_and_updates_the_seeded_installation_company(app: Application) {
    let repository = PostgresCompanyRepository::new();

    let current = repository.find().await.expect("company");
    assert_eq!(current.id, INSTALLATION_ID);
    assert_eq!(current.legal_name, "Parsun Demo, C.A.");
    assert_eq!(current.address.city.as_deref(), Some("Caracas"));

    let updated = Company {
        legal_name: "Parsun Updated, C.A.".to_owned(),
        trade_name: Some("Parsun Updated".to_owned()),
        tax_id: Some("J-999".to_owned()),
        email: Some("updated@parsun.local".to_owned()),
        phone: Some("+58-212-1111111".to_owned()),
        website: Some("https://updated.parsun.local".to_owned()),
        address: Address {
            street: Some("New Street".to_owned()),
            city: Some("Valencia".to_owned()),
            region: Some("Carabobo".to_owned()),
            country: Some("Venezuela".to_owned()),
            postal_code: Some("2001".to_owned()),
        },
        logo_path: Some("company/logo.png".to_owned()),
        pdf_logo_path: Some("company/pdf.png".to_owned()),
        ..current
    };
    repository.save(&updated).await.expect("saved");

    let reloaded = repository.find().await.expect("reloaded");
    assert_eq!(reloaded.legal_name, "Parsun Updated, C.A.");
    assert_eq!(reloaded.trade_name.as_deref(), Some("Parsun Updated"));
    assert_eq!(reloaded.address.city.as_deref(), Some("Valencia"));
    assert_eq!(reloaded.logo_path.as_deref(), Some("company/logo.png"));
    assert_eq!(reloaded.pdf_logo_path.as_deref(), Some("company/pdf.png"));

    app.assert_database_has(
        "companies",
        json!({
            "id": INSTALLATION_ID.to_string(),
            "legal_name": "Parsun Updated, C.A.",
            "city": "Valencia",
            "logo_path": "company/logo.png"
        }),
    )
    .await;
}
