package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_pdf.services;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_pdf.use_case.GenerateTopProductsReportPdfUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportPdfPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportQueryGateway;

public class GenerateTopProductsReportPdfUseCaseImpl
        implements
            GenerateTopProductsReportPdfUseCase {

    private final TopProductsReportQueryGateway query;
    private final TopProductsReportPdfPort pdfPort;

    public GenerateTopProductsReportPdfUseCaseImpl(
            TopProductsReportQueryGateway query,
            TopProductsReportPdfPort pdfPort) {
        this.query = query;
        this.pdfPort = pdfPort;
    }

    @Override
    public byte[] execute(TopProductReportFilter filter) {
        return pdfPort.generatePdf(query.query(filter));
    }
}
