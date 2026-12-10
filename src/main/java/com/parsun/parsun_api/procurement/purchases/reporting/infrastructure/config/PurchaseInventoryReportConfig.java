package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.config;

import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_excel.services.GeneratePurchaseInventoryReportExcelUseCaseImpl;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_excel.use_case.GeneratePurchaseInventoryReportExcelUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.services.GeneratePurchaseInventoryReportPdfUseCaseImpl;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_inventory_report_pdf.use_case.GeneratePurchaseInventoryReportPdfUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportExcelPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportPdfPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseInventoryReportQueryGateway;
import com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.excel.PurchaseInventoryReportExcelGenerator;
import com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.pdf.PurchaseInventoryReportPdfGenerator;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class PurchaseInventoryReportConfig {

    @Bean
    public PurchaseInventoryReportPdfPort purchaseInventoryReportPdfPort(
            PdfBranding branding) {
        return new PurchaseInventoryReportPdfGenerator(branding);
    }

    @Bean
    public PurchaseInventoryReportExcelPort purchaseInventoryReportExcelPort() {
        return new PurchaseInventoryReportExcelGenerator();
    }

    @Bean
    public GeneratePurchaseInventoryReportPdfUseCase generatePurchaseInventoryReportPdfUseCase(
            PurchaseInventoryReportQueryGateway query,
            PurchaseInventoryReportPdfPort pdf) {
        return new GeneratePurchaseInventoryReportPdfUseCaseImpl(query, pdf);
    }

    @Bean
    public GeneratePurchaseInventoryReportExcelUseCase generatePurchaseInventoryReportExcelUseCase(
            PurchaseInventoryReportQueryGateway query,
            PurchaseInventoryReportExcelPort excel) {
        return new GeneratePurchaseInventoryReportExcelUseCaseImpl(query,
                excel);
    }
}
