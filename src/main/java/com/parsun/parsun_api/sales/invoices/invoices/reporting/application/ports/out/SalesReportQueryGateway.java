package com.parsun.parsun_api.sales.invoices.invoices.reporting.application.ports.out;

import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportData;
import com.parsun.parsun_api.sales.invoices.invoices.reporting.application.dto.model.SalesReportFilter;

public interface SalesReportQueryGateway {
    SalesReportData query(SalesReportFilter filter);
}
