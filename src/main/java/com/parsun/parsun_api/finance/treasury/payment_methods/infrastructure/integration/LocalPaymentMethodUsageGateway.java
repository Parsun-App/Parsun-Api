package com.parsun.parsun_api.finance.treasury.payment_methods.infrastructure.integration;

import com.parsun.parsun_api.finance.treasury.payment_methods.application.ports.out.PaymentMethodUsageGateway;
import org.springframework.stereotype.Component;
import java.util.UUID;

@Component
public class LocalPaymentMethodUsageGateway
        implements
            PaymentMethodUsageGateway {
    private final com.parsun.parsun_api.finance.treasury.payments.collection.application.ports.in.QueryPaymentMethodUsage payments;

    public LocalPaymentMethodUsageGateway(
            com.parsun.parsun_api.finance.treasury.payments.collection.application.ports.in.QueryPaymentMethodUsage payments) {
        this.payments = payments;
    }

    @Override
    public boolean hasAssociatedRecords(UUID paymentMethodId) {
        return payments.hasUsage(paymentMethodId);
    }
}
