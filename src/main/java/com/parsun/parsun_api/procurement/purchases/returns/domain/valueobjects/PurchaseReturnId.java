package com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects;

import java.util.Objects;
import java.util.UUID;

public record PurchaseReturnId(UUID value) {

    public PurchaseReturnId {
        Objects.requireNonNull(value, "PurchaseReturnId cannot be null");
    }

    public static PurchaseReturnId of(UUID value) {
        return new PurchaseReturnId(value);
    }

    public static PurchaseReturnId generate() {
        return new PurchaseReturnId(UUID.randomUUID());
    }
}
