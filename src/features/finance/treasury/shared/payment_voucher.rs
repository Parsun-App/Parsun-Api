use laravel::http::UploadedFile;

use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};

const MAX_VOUCHER_BYTES: u64 = 10 * 1024 * 1024;
pub(crate) const VOUCHER_DIRECTORY: &str = "payments/justificantes";

fn has_reference(reference_number: Option<&str>) -> bool {
    reference_number.is_some_and(|value| !value.trim().is_empty())
}

pub(crate) fn validate_voucher(file: &UploadedFile) -> FinanceResult<()> {
    if file.size() == 0 {
        return Err(FinanceError::Validation("El justificante no puede estar vacío".into()));
    }
    if file.size() > MAX_VOUCHER_BYTES {
        return Err(FinanceError::Validation(
            "El justificante no puede superar 10 MB".into(),
        ));
    }
    let content_type = file
        .content_type()
        .or_else(|| file.client_content_type())
        .unwrap_or_default();
    let allowed = content_type == "application/pdf" || content_type.starts_with("image/");
    if !allowed {
        return Err(FinanceError::Validation(
            "El justificante debe ser una imagen o un PDF".into(),
        ));
    }
    Ok(())
}

pub(crate) async fn store_voucher_file(file: &UploadedFile) -> FinanceResult<String> {
    validate_voucher(file)?;
    file.store(VOUCHER_DIRECTORY).disk("uploads").await.map_err(|error| {
        FinanceError::Infrastructure(format!("No se pudo guardar el justificante: {error}"))
    })
}

pub async fn resolve_payment_voucher(
    reference_number: Option<&str>,
    justificante: &Option<UploadedFile>,
    voucher_path: Option<String>,
) -> FinanceResult<Option<String>> {
    let provided_path = voucher_path.filter(|value| !value.trim().is_empty());
    if !has_reference(reference_number) && justificante.is_none() && provided_path.is_none() {
        return Err(FinanceError::Validation(
            "Debe proporcionar una referencia o un justificante de pago".into(),
        ));
    }
    if let Some(file) = justificante {
        validate_voucher(file)?;
        let path =
            file.store(VOUCHER_DIRECTORY).disk("uploads").await.map_err(|error| {
                FinanceError::Infrastructure(format!("No se pudo guardar el justificante: {error}"))
            })?;
        return Ok(Some(path));
    }
    Ok(provided_path)
}
