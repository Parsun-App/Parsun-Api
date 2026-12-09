package com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.config;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchaseReportQueryGateway;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchasePdfPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.ports.out.PurchasesReportPdfPort;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_purchase_pdf.use_case.GeneratePurchasePdfUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_purchase_pdf.services.GeneratePurchasePdfUseCaseImpl;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_purchases_report_pdf.use_case.GeneratePurchasesReportPdfUseCase;
import com.parsun.parsun_api.procurement.purchases.reporting.application.generate_purchases_report_pdf.services.GeneratePurchasesReportPdfUseCaseImpl;
import com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.pdf.PurchasePdfGenerator;
import com.parsun.parsun_api.procurement.purchases.reporting.infrastructure.pdf.PurchasesReportPdfGenerator;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
@Configuration
public class PurchasesReportConfig {
    @Bean
    public PurchasePdfPort purchasePdfPort(PdfBranding branding, CompanyFeatureFlags flags) {
        return new PurchasePdfGenerator(branding, flags);
    }
    @Bean
    public PurchasesReportPdfPort purchasesReportPdfPort(PdfBranding branding) {
        return new PurchasesReportPdfGenerator(branding);
    }
    @Bean
    public GeneratePurchasePdfUseCase generatePurchasePdfUseCase(
            PurchaseReportQueryGateway query, PurchasePdfPort pdf) {
        return new GeneratePurchasePdfUseCaseImpl(query, pdf);
    }
    @Bean
    public GeneratePurchasesReportPdfUseCase generatePurchasesReportPdfUseCase(
            PurchaseReportQueryGateway query, PurchasesReportPdfPort pdf) {
        return new GeneratePurchasesReportPdfUseCaseImpl(query, pdf);
    }
}