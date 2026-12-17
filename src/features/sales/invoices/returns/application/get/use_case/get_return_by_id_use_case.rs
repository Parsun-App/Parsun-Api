use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::returns::application::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::returns::application::mappers::return_mapper::ReturnMapper;
use crate::features::sales::invoices::returns::domain::{
    exceptions::ReturnError, repository::return_repository::ReturnRepository,
};

pub struct GetReturnByIdUseCase<R: ReturnRepository> {
    repository: R,
}

impl<R: ReturnRepository> GetReturnByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute(&self, id: Uuid) -> Result<ReturnResponse, ReturnError> {
        let returned = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or(ReturnError::NotFound(id))?;
        let invoice_id = returned.invoice_id();
        let invoice_info: Option<(String, String, String)> = db::query!(
            "SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}"
        )
        .select_one_as()
        .await?;
        let (invoice_number, customer_name, customer_rif) =
            invoice_info.unwrap_or_else(|| (String::new(), String::new(), String::new()));
        Ok(ReturnMapper::to_response(
            &returned,
            &invoice_number,
            &customer_name,
            &customer_rif,
        ))
    }
}
