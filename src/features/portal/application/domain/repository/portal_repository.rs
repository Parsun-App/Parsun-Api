use super::{
    CustomerRepository, InvoiceRepository, NotificationRepository, OrderRepository, PaymentRepository,
    ProductRepository, QuoteRepository, RefreshTokenRepository,
};

pub trait PortalRepository:
    CustomerRepository
    + RefreshTokenRepository
    + OrderRepository
    + QuoteRepository
    + InvoiceRepository
    + PaymentRepository
    + ProductRepository
    + NotificationRepository
{
}

impl<T> PortalRepository for T where
    T: CustomerRepository
        + RefreshTokenRepository
        + OrderRepository
        + QuoteRepository
        + InvoiceRepository
        + PaymentRepository
        + ProductRepository
        + NotificationRepository
{
}
