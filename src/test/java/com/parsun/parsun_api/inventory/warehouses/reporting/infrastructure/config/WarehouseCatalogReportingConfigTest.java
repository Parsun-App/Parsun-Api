package com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.config;

import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.ports.out.CatalogPdfPort;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.ports.out.CatalogReportRepositoryPort;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.generate_catalog_pdf.use_case.GenerateCatalogPdfUseCase;
import com.parsun.parsun_api.inventory.warehouses.reporting.application.get_catalog_report.use_case.GetCatalogReportUseCase;
import com.parsun.parsun_api.inventory.warehouses.reporting.infrastructure.persistence.repositories.CatalogReportJpaRepository;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import static org.junit.jupiter.api.Assertions.assertNotNull;

@ExtendWith(MockitoExtension.class)
@DisplayName("InventoryReportConfig Unit Tests")
class WarehouseCatalogReportingConfigTest {

    @Mock
    private CatalogReportJpaRepository catalogReportJpaRepository;

    @Mock
    private CatalogReportRepositoryPort catalogReportRepositoryPort;

    @Mock
    private CatalogPdfPort catalogPdfPort;

    @Test
    @DisplayName("should create use case beans")
    void should_create_use_case_beans() {
        var config = new WarehouseCatalogReportingConfig();

        var getCatalogUseCase = config
                .getCatalogReportUseCase(catalogReportRepositoryPort);
        assertNotNull(getCatalogUseCase);

        var generatePdfUseCase = config.generateCatalogPdfUseCase(
                catalogReportRepositoryPort, catalogPdfPort);
        assertNotNull(generatePdfUseCase);
    }

    @Test
    @DisplayName("should create port and adapter beans")
    void should_create_port_and_adapter_beans() {
        var config = new WarehouseCatalogReportingConfig();

        assertNotNull(
                config.catalogReportRepositoryPort(catalogReportJpaRepository));
        assertNotNull(config.catalogPdfPort(new PdfBranding(), CompanyFeatureFlags.allEnabled()));
    }
}
