package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.TopProductReportData;

public interface TopProductsReportExcelPort {
    byte[] generateExcel(TopProductReportData data);
}
