use uuid::Uuid;

use super::postgres_portal_repository::PostgresPortalRepository;
use crate::features::portal::application::domain::entity::Quote;
use crate::features::portal::application::domain::repository::QuoteRepository;
use crate::features::portal::application::exceptions::portal_exception::PortalError;
use crate::features::portal::infrastructure::persistence::repositories::quote_queries;

impl QuoteRepository for PostgresPortalRepository {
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
    ) -> Result<(Vec<Quote>, i64), PortalError> {
        quote_queries::list_quotes(
            customer_id,
            date_from,
            date_to,
            status,
            product_id,
            category_id,
            search,
            order_by,
            order_dir,
            page,
            size,
        )
        .await
    }

    async fn list_all_quotes_for_customer(&self, customer_id: Uuid) -> Result<Vec<Quote>, PortalError> {
        quote_queries::list_all_quotes_for_customer(customer_id).await
    }

    async fn find_quote_by_id(&self, id: Uuid) -> Result<Option<Quote>, PortalError> {
        quote_queries::find_quote_by_id(id).await
    }

    async fn next_quote_number(&self, year: i32) -> Result<i32, PortalError> {
        quote_queries::next_quote_number(year).await
    }

    async fn insert_quote(&self, quote: &Quote) -> Result<(), PortalError> {
        quote_queries::insert_quote(quote).await
    }

    async fn replace_quote_lines(&self, quote: &Quote) -> Result<(), PortalError> {
        quote_queries::replace_quote_lines(quote).await
    }

    async fn update_quote_header(&self, quote: &Quote) -> Result<(), PortalError> {
        quote_queries::update_quote_header(quote).await
    }

    async fn cancel_quote(&self, id: Uuid, reason: &str) -> Result<(), PortalError> {
        quote_queries::cancel_quote(id, reason).await
    }

    async fn mark_quote_converted(&self, id: Uuid, order_id: Uuid, order_number: &str) -> Result<(), PortalError> {
        quote_queries::mark_quote_converted(id, order_id, order_number).await
    }
}
