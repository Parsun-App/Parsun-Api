use uuid::Uuid;

use crate::features::inventory::warehouses::reporting::application::ReportError;

pub(crate) fn to_http(error: ReportError) -> laravel::Error {
    let status = match &error {
        ReportError::Validation(_) => 400,
        ReportError::Infrastructure(_) => 500,
    };
    crate::shared::infrastructure::i18n::http_error(status, &error)
}

pub(crate) fn parse_optional_uuid(raw: Option<String>, parameter: &str) -> laravel::Result<Option<Uuid>> {
    match raw {
        Some(value) if !value.trim().is_empty() => Uuid::parse_str(value.trim()).map(Some).map_err(|_| {
            crate::shared::infrastructure::i18n::http_error(
                400,
                ReportError::Validation(format!(
                    "Invalid value '{value}' for parameter '{parameter}'. Expected a valid UUID."
                )),
            )
        }),
        _ => Ok(None),
    }
}
