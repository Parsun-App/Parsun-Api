package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_excel.services;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportFilter;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_excel.use_case.GenerateTopProductsReportExcelUseCase;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportExcelPort;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out.TopProductsReportQueryGateway;

public class GenerateTopProductsReportExcelUseCaseImpl
        implements
            GenerateTopProductsReportExcelUseCase {

    private final TopProductsReportQueryGateway query;
    private final TopProductsReportExcelPort excelPort;

    public GenerateTopProductsReportExcelUseCaseImpl(
            TopProductsReportQueryGateway query,
            TopProductsReportExcelPort excelPort) {
        this.query = query;
        this.excelPort = excelPort;
    }

    @Override
    public byte[] execute(TopProductReportFilter filter) {
        return excelPort.generateExcel(query.query(filter));
    }
}
