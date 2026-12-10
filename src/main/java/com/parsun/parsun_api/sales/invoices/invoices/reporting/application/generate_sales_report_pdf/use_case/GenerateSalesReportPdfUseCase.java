package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_pdf.use_case;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportFilter;

public interface GenerateSalesReportPdfUseCase {
    byte[] execute(SalesReportFilter filter);
}
