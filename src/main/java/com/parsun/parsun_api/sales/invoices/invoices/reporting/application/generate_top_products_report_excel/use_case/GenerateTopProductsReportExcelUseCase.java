package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.generate_top_products_report_excel.use_case;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportFilter;

public interface GenerateTopProductsReportExcelUseCase {
    byte[] execute(TopProductReportFilter filter);
}
