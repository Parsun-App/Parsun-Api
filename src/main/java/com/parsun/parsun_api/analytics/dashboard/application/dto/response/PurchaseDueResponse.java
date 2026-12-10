package com.parsun.parsun_api.analytics.dashboard.application.dto.response;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.UUID;

public record PurchaseDueResponse(UUID purchaseId, String purchaseNumber,
        UUID supplierId, String supplierName, LocalDate dueDate,
        BigDecimal amount) {
}
