package com.parsun.parsun_api.procurement.purchases.returns.domain.entity;

import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnId;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnNumber;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnType;

import java.math.BigDecimal;
import java.time.LocalDateTime;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;
import java.util.Objects;
import java.util.UUID;

public class PurchaseReturn {

    private final PurchaseReturnId id;
    private final PurchaseReturnNumber returnNumber;
    private final UUID purchaseId;
    private final UUID supplierId;
    private final PurchaseReturnType returnType;
    private final String reason;
    private final BigDecimal total;
    private final List<PurchaseReturnLine> lines;
    private final UUID createdBy;
    private final String createdByName;
    private final LocalDateTime createdAt;
    private LocalDateTime updatedAt;

    private PurchaseReturn(PurchaseReturnId id,
            PurchaseReturnNumber returnNumber, UUID purchaseId,
            UUID supplierId, PurchaseReturnType returnType, String reason,
            BigDecimal total, List<PurchaseReturnLine> lines, UUID createdBy,
            String createdByName, LocalDateTime createdAt,
            LocalDateTime updatedAt) {
        this.id = id;
        this.returnNumber = returnNumber;
        this.purchaseId = purchaseId;
        this.supplierId = supplierId;
        this.returnType = returnType;
        this.reason = reason;
        this.total = total;
        this.lines = new ArrayList<>(lines != null ? lines : List.of());
        this.createdBy = createdBy;
        this.createdByName = createdByName;
        this.createdAt = createdAt;
        this.updatedAt = updatedAt;
    }

    public static PurchaseReturn create(PurchaseReturnNumber returnNumber,
            UUID purchaseId, UUID supplierId, PurchaseReturnType returnType,
            String reason, BigDecimal total, List<PurchaseReturnLine> lines,
            UUID createdBy, String createdByName) {
        Objects.requireNonNull(returnNumber,
                "Return number cannot be null");
        Objects.requireNonNull(purchaseId, "Purchase id cannot be null");
        Objects.requireNonNull(supplierId, "Supplier id cannot be null");
        Objects.requireNonNull(returnType, "Return type cannot be null");
        Objects.requireNonNull(reason, "Reason cannot be null");
        Objects.requireNonNull(total, "Total cannot be null");
        Objects.requireNonNull(createdBy, "Created by cannot be null");
        Objects.requireNonNull(createdByName, "Created by name cannot be null");

        if (reason.isBlank()) {
            throw new IllegalArgumentException("Reason cannot be blank");
        }
        if (lines == null || lines.isEmpty()) {
            throw new IllegalArgumentException(
                    "Return must have at least one line");
        }

        BigDecimal calculatedTotal = lines.stream()
                .map(PurchaseReturnLine::getSubtotal)
                .reduce(BigDecimal.ZERO, BigDecimal::add);
        if (calculatedTotal.compareTo(total) != 0) {
            throw new IllegalArgumentException(
                    "Total does not match sum of line subtotals");
        }

        LocalDateTime now = LocalDateTime.now();
        return new PurchaseReturn(PurchaseReturnId.generate(), returnNumber,
                purchaseId, supplierId, returnType, reason, total, lines,
                createdBy, createdByName, now, now);
    }

    public static PurchaseReturn reconstitute(PurchaseReturnId id,
            PurchaseReturnNumber returnNumber, UUID purchaseId,
            UUID supplierId, PurchaseReturnType returnType, String reason,
            BigDecimal total, List<PurchaseReturnLine> lines, UUID createdBy,
            String createdByName, LocalDateTime createdAt,
            LocalDateTime updatedAt) {
        return new PurchaseReturn(id, returnNumber, purchaseId, supplierId,
                returnType, reason, total, lines, createdBy, createdByName,
                createdAt, updatedAt);
    }

    public PurchaseReturnId getId() {
        return id;
    }
    public PurchaseReturnNumber getReturnNumber() {
        return returnNumber;
    }
    public UUID getPurchaseId() {
        return purchaseId;
    }
    public UUID getSupplierId() {
        return supplierId;
    }
    public PurchaseReturnType getReturnType() {
        return returnType;
    }
    public String getReason() {
        return reason;
    }
    public BigDecimal getTotal() {
        return total;
    }
    public List<PurchaseReturnLine> getLines() {
        return Collections.unmodifiableList(lines);
    }
    public UUID getCreatedBy() {
        return createdBy;
    }
    public String getCreatedByName() {
        return createdByName;
    }
    public LocalDateTime getCreatedAt() {
        return createdAt;
    }
    public LocalDateTime getUpdatedAt() {
        return updatedAt;
    }
}
