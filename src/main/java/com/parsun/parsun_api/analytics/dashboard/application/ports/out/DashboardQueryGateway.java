package com.parsun.parsun_api.analytics.dashboard.application.ports.out;

import com.parsun.parsun_api.analytics.dashboard.application.dto.response.DashboardSummaryResponse;
import com.parsun.parsun_api.analytics.dashboard.application.dto.response.InvoiceDueResponse;
import com.parsun.parsun_api.analytics.dashboard.application.dto.response.MonthlySalesResponse;
import com.parsun.parsun_api.analytics.dashboard.application.dto.response.ProfitSummaryResponse;
import com.parsun.parsun_api.analytics.dashboard.application.dto.response.PurchaseDueResponse;
import com.parsun.parsun_api.analytics.dashboard.application.dto.response.TopItemResponse;

import java.util.List;
import java.util.Map;

public interface DashboardQueryGateway {
    DashboardSummaryResponse getSummary();
    List<MonthlySalesResponse> getMonthlySales();
    List<MonthlySalesResponse> getSalesTrend(String period);
    ProfitSummaryResponse getProfitSummary(String period);
    List<TopItemResponse> getTopProducts(int limit);
    List<TopItemResponse> getTopCustomers(int limit);
    List<Map<String, Object>> getRecentActivity();
    List<InvoiceDueResponse> getInvoiceDueSchedule(String scope);
    List<PurchaseDueResponse> getPurchaseDueSchedule(String scope);
}
