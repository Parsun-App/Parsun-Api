package com.parsun.parsun_api.finance.treasury.receivables.application.dto.response;

import java.math.BigDecimal;
import java.time.LocalDateTime;

public record ReceivablesSummaryResponse(BigDecimal totalDebt,
        long totalCustomersWithDebt, long totalInvoicesWithDebt,
        BigDecimal totalPendingValidationAmount,
        BigDecimal totalCustomerBalance,
        BigDecimal overdueDebt, long overdueInvoicesCount,
        long overdueCustomersCount,
        BigDecimal currentDebt, long currentInvoicesCount,
        long currentCustomersCount, LocalDateTime calculatedAt) {
    public static ReceivablesSummaryResponse empty() {
        return new ReceivablesSummaryResponse(BigDecimal.ZERO, 0L, 0L,
                BigDecimal.ZERO, BigDecimal.ZERO,
                BigDecimal.ZERO, 0L, 0L, BigDecimal.ZERO, 0L, 0L,
                LocalDateTime.now());
    }
}
