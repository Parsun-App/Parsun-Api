use uuid::Uuid;

use crate::features::sales::quotes::reporting::application::generate_quote_pdf::use_case::generate_quote_pdf_use_case::GenerateQuotePdfUseCase;
use crate::features::sales::quotes::reporting::application::ports::out::quote_pdf_port::QuotePdfPort;
use crate::features::sales::quotes::reporting::application::ports::out::quote_query_gateway::QuoteQueryGateway;

pub struct GenerateQuotePdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}
impl<Q, P> GenerateQuotePdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}
impl<Q, P> GenerateQuotePdfUseCase for GenerateQuotePdfUseCaseImpl<Q, P>
where
    Q: QuoteQueryGateway,
    P: QuotePdfPort,
{
    async fn execute(&self, id: Uuid) -> laravel::Result<Option<Vec<u8>>> {
        let Some(data) = self.query.find_quote_document(id).await? else {
            return Ok(None);
        };
        Ok(Some(self.pdf.render_quote(&data)))
    }
}
