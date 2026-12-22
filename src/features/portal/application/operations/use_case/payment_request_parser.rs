use laravel::http::{Request, UploadedFile};
use serde::de::DeserializeOwned;

use crate::features::portal::application::dto::request::{
    PayPortalDebtUpload, PayPortalInvoiceUpload, PayPortalOrderUpload, PayPortalPartialDebtUpload,
    RegisterPortalPaymentUpload,
};
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[derive(Debug, Default, Clone)]
pub(crate) struct PaymentUploads {
    pub legacy_voucher: Option<String>,
    pub split_vouchers: Vec<String>,
}

pub(crate) async fn resolve_payment_request<T, U>(request: &Request) -> Result<(T, PaymentUploads), PortalError>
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
        let (request_file, legacy_voucher, split_vouchers) = upload.into_parts();
        let bytes = request_file
            .bytes()
            .await
            .map_err(|error| PortalError::Validation(format!("Invalid payment upload: {error}")))?;
        let payload = serde_json::from_slice::<T>(&bytes)
            .map_err(|error| PortalError::Validation(format!("Invalid payment request: {error}")))?;
        let legacy_voucher = store_voucher(legacy_voucher).await?;
        let mut stored_split_vouchers = Vec::new();
        for file in split_vouchers {
            let path = store_voucher(Some(file)).await?;
            if let Some(path) = path {
                stored_split_vouchers.push(path);
            }
        }
        return Ok((
            payload,
            PaymentUploads {
                legacy_voucher,
                split_vouchers: stored_split_vouchers,
            },
        ));
    }
    let payload = request
        .validate()
        .await
        .map_err(|error| PortalError::Validation(error.to_string()))?;
    Ok((payload, PaymentUploads::default()))
}

pub(crate) trait PaymentUpload {
    fn into_parts(self) -> (UploadedFile, Option<UploadedFile>, Vec<UploadedFile>);
}

macro_rules! payment_upload {
    ($($upload:ty),+) => {
        $(
            impl PaymentUpload for $upload {
                fn into_parts(self) -> (UploadedFile, Option<UploadedFile>, Vec<UploadedFile>) {
                    (
                        self.request,
                        self.justificante,
                        self.justificantes.unwrap_or_default(),
                    )
                }
            }
        )+
    };
}

payment_upload!(
    PayPortalInvoiceUpload,
    PayPortalDebtUpload,
    PayPortalOrderUpload,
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
