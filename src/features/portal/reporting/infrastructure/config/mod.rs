use crate::features::catalog::products::reporting::infrastructure::integration::file_storage_media_adapter::FileStorageMediaAdapter;
use crate::features::catalog::products::reporting::infrastructure::pdf::CommercialCatalogPdfGenerator;
use crate::features::portal::infrastructure::config::portal_bean_config::portal_repository;
use crate::features::portal::infrastructure::persistence::adapters::PostgresPortalRepository;
use crate::features::portal::reporting::application::{
    DownloadPortalInvoicePdfUseCase, DownloadPortalOrderPdfUseCase, DownloadPortalQuotePdfUseCase,
    GeneratePortalCatalogPdfUseCase,
};

pub fn catalog_pdf_use_case()
-> GeneratePortalCatalogPdfUseCase<PostgresPortalRepository, CommercialCatalogPdfGenerator<FileStorageMediaAdapter>> {
    GeneratePortalCatalogPdfUseCase::new(
        portal_repository(),
        CommercialCatalogPdfGenerator::new(FileStorageMediaAdapter::new()),
    )
}

pub fn order_pdf_use_case() -> DownloadPortalOrderPdfUseCase<PostgresPortalRepository> {
    DownloadPortalOrderPdfUseCase::new(portal_repository())
}

pub fn quote_pdf_use_case() -> DownloadPortalQuotePdfUseCase<PostgresPortalRepository> {
    DownloadPortalQuotePdfUseCase::new(portal_repository())
}

pub fn invoice_pdf_use_case() -> DownloadPortalInvoicePdfUseCase<PostgresPortalRepository> {
    DownloadPortalInvoicePdfUseCase::new(portal_repository())
}
