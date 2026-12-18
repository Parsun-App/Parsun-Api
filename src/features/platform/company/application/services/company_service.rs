use crate::features::platform::company::application::dto::request::company_request::CompanyRequest;
use crate::features::platform::company::application::exceptions::CompanyError;
use crate::features::platform::company::application::ports::out::company_media_storage::CompanyMediaStorage;
use crate::features::platform::company::domain::entity::company::{Address, Company, INSTALLATION_ID, clean};
use crate::features::platform::company::domain::repository::company_repository::CompanyRepository;

fn validate_text(
    value: Option<&str>,
    max: usize,
    required: bool,
    message: &str,
) -> Result<Option<String>, CompanyError> {
    let cleaned = clean(value);
    if required && cleaned.is_none() {
        return Err(CompanyError::Validation(message.into()));
    }
    if let Some(value) = &cleaned {
        if value.chars().count() > max {
            return Err(CompanyError::Validation(message.into()));
        }
    }
    Ok(cleaned)
}

pub fn validate_request(
    request: &CompanyRequest,
) -> Result<
    (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Address,
    ),
    CompanyError,
> {
    let legal_name =
        validate_text(request.legal_name.as_deref(), 200, true, "Legal name is required")?.unwrap_or_default();
    let trade_name = validate_text(request.trade_name.as_deref(), 200, false, "Invalid trade name")?;
    let tax_id = validate_text(request.tax_id.as_deref(), 50, false, "Invalid tax id")?;
    let email = validate_text(request.email.as_deref(), 254, false, "Invalid email")?;
    if let Some(email) = &email {
        if !email.contains('@') || email.starts_with('@') || email.ends_with('@') {
            return Err(CompanyError::Validation("Invalid email".into()));
        }
    }
    let phone = validate_text(request.phone.as_deref(), 40, false, "Invalid phone")?;
    let website = validate_text(request.website.as_deref(), 255, false, "Invalid website")?;
    if let Some(website) = &website {
        if !(website.starts_with("http://") || website.starts_with("https://"))
            || website.chars().any(|c| c.is_whitespace())
        {
            return Err(CompanyError::Validation("Website must use HTTP or HTTPS".into()));
        }
    }
    let address = request
        .address
        .as_ref()
        .ok_or_else(|| CompanyError::Validation("Address is required".into()))?;
    let address = Address {
        street: validate_text(address.street.as_deref(), 255, false, "Invalid street")?,
        city: validate_text(address.city.as_deref(), 100, false, "Invalid city")?,
        region: validate_text(address.region.as_deref(), 100, false, "Invalid region")?,
        country: validate_text(address.country.as_deref(), 100, false, "Invalid country")?,
        postal_code: validate_text(address.postal_code.as_deref(), 30, false, "Invalid postal code")?,
    };
    Ok((legal_name, trade_name, tax_id, email, phone, website, address))
}

pub async fn find<R: CompanyRepository>(repository: &R) -> Result<Company, CompanyError> {
    Ok(repository.find().await?)
}

pub async fn update<R: CompanyRepository>(repository: &R, request: CompanyRequest) -> Result<Company, CompanyError> {
    let previous = repository.lock().await?;
    let (legal_name, trade_name, tax_id, email, phone, website, address) = validate_request(&request)?;
    let company = Company {
        id: INSTALLATION_ID,
        legal_name,
        trade_name,
        tax_id,
        email,
        phone,
        website,
        address,
        logo_path: previous.logo_path,
        pdf_logo_path: previous.pdf_logo_path,
    };
    repository.save(&company).await?;
    Ok(company)
}

async fn update_paths<R: CompanyRepository>(
    repository: &R,
    logo: Option<Option<String>>,
    pdf_logo: Option<Option<String>>,
) -> Result<(Company, Option<String>, Option<String>), CompanyError> {
    let previous = repository.lock().await?;
    let old_logo = previous.logo_path.clone();
    let old_pdf = previous.pdf_logo_path.clone();
    let company = Company {
        logo_path: logo.unwrap_or(previous.logo_path),
        pdf_logo_path: pdf_logo.unwrap_or(previous.pdf_logo_path),
        ..previous
    };
    repository.save(&company).await?;
    Ok((company, old_logo, old_pdf))
}

pub async fn upload_logo<R: CompanyRepository, S: CompanyMediaStorage>(
    repository: &R,
    storage: &S,
    bytes: &[u8],
) -> Result<Company, CompanyError> {
    let mut previous = repository.lock().await?;
    let path = storage.store(bytes).await?;
    previous.logo_path = Some(path);
    repository.save(&previous).await?;
    Ok(previous)
}

pub async fn delete_logo<R: CompanyRepository, S: CompanyMediaStorage>(
    repository: &R,
    storage: &S,
) -> Result<Company, CompanyError> {
    let (company, old_logo, _) = update_paths(repository, Some(None), None).await?;
    storage.delete(old_logo.as_deref()).await;
    Ok(company)
}

pub async fn logo<R: CompanyRepository, S: CompanyMediaStorage>(
    repository: &R,
    storage: &S,
) -> Result<Option<Vec<u8>>, CompanyError> {
    let company = repository.find().await?;
    match company.logo_path {
        Some(path) => Ok(storage.load(&path).await),
        None => Ok(None),
    }
}

pub async fn upload_pdf_logo<R: CompanyRepository, S: CompanyMediaStorage>(
    repository: &R,
    storage: &S,
    bytes: &[u8],
) -> Result<Company, CompanyError> {
    let mut previous = repository.lock().await?;
    let path = storage.store(bytes).await?;
    previous.pdf_logo_path = Some(path);
    repository.save(&previous).await?;
    Ok(previous)
}

pub async fn delete_pdf_logo<R: CompanyRepository, S: CompanyMediaStorage>(
    repository: &R,
    storage: &S,
) -> Result<Company, CompanyError> {
    let (company, _, old_pdf) = update_paths(repository, None, Some(None)).await?;
    storage.delete(old_pdf.as_deref()).await;
    Ok(company)
}

pub async fn pdf_logo<R: CompanyRepository, S: CompanyMediaStorage>(
    repository: &R,
    storage: &S,
) -> Result<Option<Vec<u8>>, CompanyError> {
    let company = repository.find().await?;
    match company.pdf_logo_path {
        Some(path) => Ok(storage.load(&path).await),
        None => Ok(None),
    }
}

pub fn pdf_logo_preview() -> Vec<u8> {
    b"%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Kids[3 0 R]/Count 1>>endobj\n3 0 obj<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n".to_vec()
}
