package com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.config;

import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.ports.out.CatalogExcelPort;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.ports.out.CatalogPdfPort;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.ports.out.CatalogReportRepositoryPort;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.generate_catalog_excel.use_case.GenerateCatalogExcelUseCase;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.generate_catalog_excel.services.GenerateCatalogExcelUseCaseImpl;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.generate_catalog_pdf.use_case.GenerateCatalogPdfUseCase;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.generate_catalog_pdf.services.GenerateCatalogPdfUseCaseImpl;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.get_catalog_report.use_case.GetCatalogReportUseCase;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.get_catalog_report.services.GetCatalogReportUseCaseImpl;
import com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.excel.CatalogExcelGenerator;
import com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.pdf.CatalogPdfGenerator;
import com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.persistence.repositories.CatalogReportJpaRepository;
import com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.persistence.adapters.CatalogReportRepositoryAdapter;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class WarehouseCatalogReportingConfig {

    @Bean
    public CatalogReportRepositoryPort catalogReportRepositoryPort(
            CatalogReportJpaRepository catalogReportJpaRepository) {
        return new CatalogReportRepositoryAdapter(catalogReportJpaRepository);
    }

    @Bean
    public GetCatalogReportUseCase getCatalogReportUseCase(
            CatalogReportRepositoryPort catalogReportRepositoryPort) {
        return new GetCatalogReportUseCaseImpl(catalogReportRepositoryPort);
    }

    @Bean
    public CatalogPdfPort catalogPdfPort(PdfBranding branding, CompanyFeatureFlags flags) {
        return new CatalogPdfGenerator(branding, flags);
    }

    @Bean
    public GenerateCatalogPdfUseCase generateCatalogPdfUseCase(
            CatalogReportRepositoryPort catalogReportRepositoryPort,
            CatalogPdfPort catalogPdfPort) {
        return new GenerateCatalogPdfUseCaseImpl(catalogReportRepositoryPort,
                catalogPdfPort);
    }

    @Bean
    public CatalogExcelPort catalogExcelPort() {
        return new CatalogExcelGenerator();
    }

    @Bean
    public GenerateCatalogExcelUseCase generateCatalogExcelUseCase(
            CatalogReportRepositoryPort catalogReportRepositoryPort,
            CatalogExcelPort catalogExcelPort) {
        return new GenerateCatalogExcelUseCaseImpl(catalogReportRepositoryPort,
                catalogExcelPort);
    }
}
