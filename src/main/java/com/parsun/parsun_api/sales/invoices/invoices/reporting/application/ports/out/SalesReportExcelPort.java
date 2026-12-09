package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportData;

public interface SalesReportExcelPort {
    byte[] generateExcel(SalesReportData data);
}
