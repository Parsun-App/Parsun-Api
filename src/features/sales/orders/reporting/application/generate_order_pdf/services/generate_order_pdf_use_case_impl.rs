use uuid::Uuid;

use crate::features::sales::orders::reporting::application::generate_order_pdf::use_case::generate_order_pdf_use_case::GenerateOrderPdfUseCase;
use crate::features::sales::orders::reporting::application::ports::out::order_pdf_port::OrderPdfPort;
use crate::features::sales::orders::reporting::application::ports::out::order_query_gateway::OrderQueryGateway;

pub struct GenerateOrderPdfUseCaseImpl<Q, P> {
    query: Q,
    pdf: P,
}
impl<Q, P> GenerateOrderPdfUseCaseImpl<Q, P> {
    pub fn new(query: Q, pdf: P) -> Self {
        Self { query, pdf }
    }
}
impl<Q, P> GenerateOrderPdfUseCase for GenerateOrderPdfUseCaseImpl<Q, P>
where
    Q: OrderQueryGateway,
    P: OrderPdfPort,
{
    async fn execute(&self, id: Uuid) -> laravel::Result<Option<Vec<u8>>> {
        let Some(data) = self.query.find_order_document(id).await? else {
            return Ok(None);
        };
        Ok(Some(self.pdf.render_order(&data)))
    }
}
