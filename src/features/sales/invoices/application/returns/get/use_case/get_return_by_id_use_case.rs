use laravel::db;
use uuid::Uuid;

use crate::features::sales::invoices::application::returns::dto::response::return_response::ReturnResponse;
use crate::features::sales::invoices::application::returns::mappers::return_mapper::ReturnMapper;
use crate::features::sales::invoices::domain::{
    exceptions::ReturnError, repository::return_repository::ReturnRepository,
};

pub struct GetReturnByIdUseCase<R: ReturnRepository> {
    repository: R,
}

impl<R: ReturnRepository> GetReturnByIdUseCase<R> {
    pub fn new(repository: R) -> Self {
        Self { repository }
    }

    pub async fn execute_global(&self, id: Uuid) -> Result<ReturnResponse, ReturnError> {
        let returned = self.repository.find_by_id(id).await?.ok_or(ReturnError::NotFound(id))?;
        self.execute(returned.invoice_id(), id).await
    }

    pub async fn execute(&self, invoice_id: Uuid, id: Uuid) -> Result<ReturnResponse, ReturnError> {
        let returned = self.repository.find_by_id(id).await?.ok_or(ReturnError::NotFound(id))?;
        if returned.invoice_id() != invoice_id {
            return Err(ReturnError::NotFound(id));
        }
        let invoice_info: Option<(String, String, String)> =
            db::query!("SELECT invoice_number, customer_name, customer_rif FROM invoices WHERE id = {invoice_id}")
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
