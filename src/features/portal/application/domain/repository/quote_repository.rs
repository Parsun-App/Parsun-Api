use uuid::Uuid;

use crate::features::portal::application::domain::entity::Quote;
use crate::features::portal::application::exceptions::portal_exception::PortalError;

#[allow(async_fn_in_trait)]
pub trait QuoteRepository {
    async fn list_quotes(
        &self,
        customer_id: Uuid,
        date_from: Option<&str>,
        date_to: Option<&str>,
        status: Option<&str>,
        product_id: Option<Uuid>,
        category_id: Option<Uuid>,
        search: Option<&str>,
        order_by: Option<&str>,
        order_dir: Option<&str>,
        page: i64,
        size: i64,
    ) -> Result<(Vec<Quote>, i64), PortalError>;
    async fn list_all_quotes_for_customer(&self, customer_id: Uuid) -> Result<Vec<Quote>, PortalError>;
    async fn find_quote_by_id(&self, id: Uuid) -> Result<Option<Quote>, PortalError>;
    async fn next_quote_number(&self, year: i32) -> Result<i32, PortalError>;
    async fn insert_quote(&self, quote: &Quote) -> Result<(), PortalError>;
    async fn replace_quote_lines(&self, quote: &Quote) -> Result<(), PortalError>;
    async fn update_quote_header(&self, quote: &Quote) -> Result<(), PortalError>;
    async fn cancel_quote(&self, id: Uuid, reason: &str) -> Result<(), PortalError>;
    async fn mark_quote_converted(&self, id: Uuid, order_id: Uuid, order_number: &str) -> Result<(), PortalError>;
}
