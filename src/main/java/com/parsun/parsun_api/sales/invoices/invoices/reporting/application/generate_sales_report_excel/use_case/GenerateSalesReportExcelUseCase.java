package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_sales_report_excel.use_case;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportFilter;

public interface GenerateSalesReportExcelUseCase {
    byte[] execute(SalesReportFilter filter);
}
