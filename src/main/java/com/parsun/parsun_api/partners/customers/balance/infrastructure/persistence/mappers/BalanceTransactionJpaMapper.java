package com.parsun.parsun_api.partners.customers.balance.infrastructure.persistence.mappers;

import com.parsun.parsun_api.partners.customers.balance.domain.entity.BalanceTransaction;
import com.parsun.parsun_api.partners.customers.balance.domain.valueobjects.BalanceType;
import com.parsun.parsun_api.partners.customers.balance.infrastructure.persistence.entities.BalanceTransactionEntity;

public final class BalanceTransactionJpaMapper {

    private BalanceTransactionJpaMapper() {
    }

    public static BalanceTransactionEntity toEntity(BalanceTransaction domain) {
        BalanceTransactionEntity entity = new BalanceTransactionEntity();
        entity.setId(domain.getId());
        entity.setCustomerId(domain.getCustomerId());
        entity.setType(domain.getType().name());
        entity.setAmount(domain.getAmount());
        entity.setReferenceType(domain.getReferenceType().name());
        entity.setReferenceId(domain.getReferenceId());
        entity.setNumber(domain.getNumber());
        entity.setReferenceNumber(domain.getReferenceNumber());
        entity.setCreatedBy(domain.getCreatedBy());
        entity.setCreatedAt(domain.getCreatedAt());
        return entity;
    }

    @SuppressWarnings("unused")
    public static BalanceTransaction toDomain(BalanceTransactionEntity entity) {
        return BalanceTransaction.reconstitute(entity.getId(),
                entity.getCustomerId(),
                toBalanceType(entity.getType()),
                entity.getAmount(),
                toBalanceType(entity.getReferenceType()),
                entity.getReferenceId(), entity.getNumber(),
                entity.getReferenceNumber(), entity.getCreatedBy(),
                entity.getCreatedAt());
    }

    private static BalanceType toBalanceType(String value) {
        if (value == null || value.isBlank()) {
            return BalanceType.INVOICES;
        }
        return switch (value.trim().toUpperCase()) {
            case "FAC", "CHD", "INVOICE", "INVOICES" ->
                BalanceType.INVOICES;
            case "ADV", "ADVANCED" -> BalanceType.ADVANCED;
            case "RET", "RETURNS" -> BalanceType.RETURNS;
            case "PAY", "PAYMENTS" -> BalanceType.PAYMENTS;
            case "REF", "REFUND" -> BalanceType.REFUND;
            case "CREDIT_NOTE", "CN" -> BalanceType.CREDIT_NOTE;
            default -> {
                try {
                    yield BalanceType.valueOf(value.trim().toUpperCase());
                } catch (IllegalArgumentException exception) {
                    yield BalanceType.INVOICES;
                }
            }
        };
    }
}
