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
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_excel.services.GenerateSalesReportExcelUseCaseImpl;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_excel.use_case.GenerateSalesReportExcelUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_pdf.services.GenerateSalesReportPdfUseCaseImpl;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_pdf.use_case.GenerateSalesReportPdfUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportExcelPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportPdfPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportQueryGateway;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.excel.SalesReportExcelGenerator;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.pdf.SalesReportPdfGenerator;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.adapters.SalesReportQueryAdapter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.infrastructure.persistence.repositories.SalesReportJpaRepository;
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

    @Bean
    public SalesReportQueryGateway salesReportQueryGateway(
            SalesReportJpaRepository repository) {
        return new SalesReportQueryAdapter(repository);
    }

    @Bean
    public SalesReportPdfPort salesReportPdfPort(PdfBranding branding,
            CompanyFeatureFlags flags) {
        return new SalesReportPdfGenerator(branding, flags);
    }

    @Bean
    public SalesReportExcelPort salesReportExcelPort(
            CompanyFeatureFlags flags) {
        return new SalesReportExcelGenerator(flags);
    }

    @Bean
    public GenerateSalesReportPdfUseCase generateSalesReportPdfUseCase(
            SalesReportQueryGateway query, SalesReportPdfPort pdf) {
        return new GenerateSalesReportPdfUseCaseImpl(query, pdf);
    }

    @Bean
    public GenerateSalesReportExcelUseCase generateSalesReportExcelUseCase(
            SalesReportQueryGateway query, SalesReportExcelPort excel) {
        return new GenerateSalesReportExcelUseCaseImpl(query, excel);
    }
}
