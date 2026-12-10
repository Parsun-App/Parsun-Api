package com.parsun.parsun_api.procurement.purchases.returns.application.dto.response;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.UUID;

public record PurchaseReturnListResponse(UUID id, String returnNumber,
        UUID purchaseId, String purchaseNumber, UUID supplierId,
        String supplierName, String returnType, String reason,
        BigDecimal total, int lineCount, LocalDateTime createdAt) {
}
