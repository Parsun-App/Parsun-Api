package com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects;

import java.util.Objects;

public record PurchaseReturnNumber(String value) {

    private static final String PREFIX = "PRET";
    private static final String FORMAT = "%s-%d-%04d";

    public PurchaseReturnNumber {
        Objects.requireNonNull(value, "PurchaseReturnNumber cannot be null");
        if (value.isBlank()) {
            throw new IllegalArgumentException(
                    "PurchaseReturnNumber cannot be blank");
        }
    }

    public static PurchaseReturnNumber of(int year, int sequence) {
        if (sequence <= 0) {
            throw new IllegalArgumentException(
                    "Sequence must be greater than zero");
        }
        return new PurchaseReturnNumber(
                String.format(FORMAT, PREFIX, year, sequence));
    }
}
