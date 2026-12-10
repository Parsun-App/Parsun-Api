package com.parsun.parsun_api.procurement.purchases.domain.valueobjects;

public enum PurchaseStatus {
    DRAFT, MANUFACTURING, SENT, RECEIVING, CONFIRMED, PAID, PARTIALLY_PAID,
    OVERDUE, CANCELLED, PARTIAL_RETURN, FULLY_RETURNED;

    public boolean isPreConfirmation() {
        return this == DRAFT || this == MANUFACTURING || this == SENT
                || this == RECEIVING;
    }

    public boolean hasReceivedStock() {
        return this == CONFIRMED || this == PAID || this == PARTIALLY_PAID
                || this == OVERDUE;
    }

    public boolean canReturn() {
        return this != CANCELLED && this != FULLY_RETURNED;
    }
}
