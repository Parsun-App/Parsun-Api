package com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.config;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_excel.services.GenerateTopProductsReportExcelUseCaseImpl;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_excel.use_case.GenerateTopProductsReportExcelUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_pdf.services.GenerateTopProductsReportPdfUseCaseImpl;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_pdf.use_case.GenerateTopProductsReportPdfUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportExcelPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportPdfPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportQueryGateway;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.excel.TopProductsReportExcelGenerator;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.pdf.TopProductsReportPdfGenerator;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.adapters.TopProductsReportQueryAdapter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.repositories.TopProductsReportJpaRepository;
import com.parsun.parsun_api.shared.domain.services.CompanyFeatureFlags;
import com.parsun.parsun_api.shared.infrastructure.pdf.PdfBranding;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class TopProductsReportConfig {

    @Bean
    public TopProductsReportQueryGateway topProductsReportQueryGateway(
            TopProductsReportJpaRepository repository) {
        return new TopProductsReportQueryAdapter(repository);
    }

    @Bean
    public TopProductsReportPdfPort topProductsReportPdfPort(
            PdfBranding branding, CompanyFeatureFlags flags) {
        return new TopProductsReportPdfGenerator(branding, flags);
    }

    @Bean
    public TopProductsReportExcelPort topProductsReportExcelPort(
            CompanyFeatureFlags flags) {
        return new TopProductsReportExcelGenerator(flags);
    }

    @Bean
    public GenerateTopProductsReportPdfUseCase generateTopProductsReportPdfUseCase(
            TopProductsReportQueryGateway query,
            TopProductsReportPdfPort pdf) {
        return new GenerateTopProductsReportPdfUseCaseImpl(query, pdf);
    }

    @Bean
    public GenerateTopProductsReportExcelUseCase generateTopProductsReportExcelUseCase(
            TopProductsReportQueryGateway query,
            TopProductsReportExcelPort excel) {
        return new GenerateTopProductsReportExcelUseCaseImpl(query, excel);
    }
}
