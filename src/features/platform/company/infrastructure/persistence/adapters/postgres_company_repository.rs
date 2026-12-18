use laravel::db;
use uuid::Uuid;

use crate::features::platform::company::domain::entity::company::{Address, Company, INSTALLATION_ID};
use crate::features::platform::company::domain::repository::company_repository::CompanyRepository;

#[derive(Debug, db::FromRow)]
struct CompanyRow {
    id: Uuid,
    legal_name: String,
    trade_name: Option<String>,
    tax_id: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    website: Option<String>,
    street: Option<String>,
    city: Option<String>,
    region: Option<String>,
    country: Option<String>,
    postal_code: Option<String>,
    logo_path: Option<String>,
    pdf_logo_path: Option<String>,
}

impl CompanyRow {
    fn into_domain(self) -> Company {
        Company {
            id: INSTALLATION_ID,
            legal_name: self.legal_name,
            trade_name: self.trade_name,
            tax_id: self.tax_id,
            email: self.email,
            phone: self.phone,
            website: self.website,
            address: Address {
                street: self.street,
                city: self.city,
                region: self.region,
                country: self.country,
                postal_code: self.postal_code,
            },
            logo_path: self.logo_path,
            pdf_logo_path: self.pdf_logo_path,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PostgresCompanyRepository;

impl PostgresCompanyRepository {
    pub fn new() -> Self {
        Self
    }

    async fn select(&self) -> laravel::Result<Option<CompanyRow>> {
        db::query!(
            "SELECT id, legal_name, trade_name, tax_id, email, phone, website,
                    street, city, region, country, postal_code, logo_path, pdf_logo_path
             FROM companies WHERE singleton_key = 1"
        )
        .select_one_as()
        .await
    }
}

impl CompanyRepository for PostgresCompanyRepository {
    async fn find(&self) -> laravel::Result<Company> {
        let row = self
            .select()
            .await?
            .ok_or_else(|| laravel::abort_with(404, "Company not found"))?;
        Ok(row.into_domain())
    }

    async fn lock(&self) -> laravel::Result<Company> {
        self.find().await
    }

    async fn save(&self, company: &Company) -> laravel::Result<()> {
        let legal_name = company.legal_name.clone();
        let trade_name = company.trade_name.clone();
        let tax_id = company.tax_id.clone();
        let email = company.email.clone();
        let phone = company.phone.clone();
        let website = company.website.clone();
        let street = company.address.street.clone();
        let city = company.address.city.clone();
        let region = company.address.region.clone();
        let country = company.address.country.clone();
        let postal_code = company.address.postal_code.clone();
        let logo_path = company.logo_path.clone();
        let pdf_logo_path = company.pdf_logo_path.clone();
        db::query!(
            "UPDATE companies SET
                legal_name = {legal_name}, trade_name = {trade_name}, tax_id = {tax_id},
                email = {email}, phone = {phone}, website = {website}, street = {street},
                city = {city}, region = {region}, country = {country}, postal_code = {postal_code},
                logo_path = {logo_path}, pdf_logo_path = {pdf_logo_path}
             WHERE singleton_key = 1"
        )
        .update()
        .await?;
        Ok(())
    }
}
