use laravel::http::{Request, UploadedFile};
use serde::de::DeserializeOwned;

use crate::features::portal::application::dto::request::{
    PayPortalDebtUpload, PayPortalInvoiceUpload, PayPortalPartialDebtUpload, RegisterPortalPaymentUpload,
};
use crate::features::portal::application::exceptions::portal_exception::PortalError;

pub(crate) async fn resolve_payment_request<T, U>(request: &Request) -> Result<(T, Option<String>), PortalError>
where
    T: DeserializeOwned + laravel::validation::ValidatesRequest + Send,
    U: DeserializeOwned + laravel::validation::ValidatesRequest + PaymentUpload + Send,
{
    if request
        .header("content-type")
        .is_some_and(|value| value.starts_with("multipart/form-data"))
    {
        let upload: U = request
            .validate()
            .await
            .map_err(|error| PortalError::Validation(error.to_string()))?;
        let (request_file, justificante) = upload.into_parts();
        let bytes = request_file
            .bytes()
            .await
            .map_err(|error| PortalError::Validation(format!("Invalid payment upload: {error}")))?;
        let payload = serde_json::from_slice::<T>(&bytes)
            .map_err(|error| PortalError::Validation(format!("Invalid payment request: {error}")))?;
        let voucher_path = store_voucher(justificante).await?;
        return Ok((payload, voucher_path));
    }
    let payload = request
        .validate()
        .await
        .map_err(|error| PortalError::Validation(error.to_string()))?;
    Ok((payload, None))
}

pub(crate) trait PaymentUpload {
    fn into_parts(self) -> (UploadedFile, Option<UploadedFile>);
}

macro_rules! payment_upload {
    ($($upload:ty),+) => {
        $(
            impl PaymentUpload for $upload {
                fn into_parts(self) -> (UploadedFile, Option<UploadedFile>) {
                    (self.request, self.justificante)
                }
            }
        )+
    };
}

payment_upload!(
    PayPortalInvoiceUpload,
    PayPortalDebtUpload,
    PayPortalPartialDebtUpload,
    RegisterPortalPaymentUpload
);

async fn store_voucher(file: Option<UploadedFile>) -> Result<Option<String>, PortalError> {
    let Some(file) = file else {
        return Ok(None);
    };
    if file.size() == 0 {
        return Ok(None);
    }
    let path = file
        .store("payments/justificantes")
        .await
        .map_err(|error| PortalError::Infrastructure(format!("Error storing justificante file: {error}")))?;
    Ok(Some(path))
}
