package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_pdf.services;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_pdf.use_case.GenerateSalesReportPdfUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportPdfPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.SalesReportQueryGateway;

public class GenerateSalesReportPdfUseCaseImpl
        implements
            GenerateSalesReportPdfUseCase {

    private final SalesReportQueryGateway query;
    private final SalesReportPdfPort pdfPort;

    public GenerateSalesReportPdfUseCaseImpl(SalesReportQueryGateway query,
            SalesReportPdfPort pdfPort) {
        this.query = query;
        this.pdfPort = pdfPort;
    }

    @Override
    public byte[] execute(SalesReportFilter filter) {
        return pdfPort.generatePdf(query.query(filter));
    }
}
