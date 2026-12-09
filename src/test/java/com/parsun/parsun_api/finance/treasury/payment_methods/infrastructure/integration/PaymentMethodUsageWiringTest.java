package com.parsun.parsun_api.finance.treasury.payment_methods.infrastructure.integration;

import com.parsun.parsun_api.finance.treasury.payment_methods.application.ports.out.PaymentMethodUsageGateway;
import com.parsun.parsun_api.finance.treasury.payments.collection.infrastructure.persistence.repositories.PaymentJpaRepository;
import org.junit.jupiter.api.Test;
import org.springframework.context.annotation.AnnotationConfigApplicationContext;
import java.util.UUID;
import static org.junit.jupiter.api.Assertions.*;
import static org.mockito.Mockito.*;

class PaymentMethodUsageWiringTest {
    @Test
    void should_wire_payments_query_into_usage_gateway() {
        PaymentJpaRepository payments = mock(PaymentJpaRepository.class);
        UUID id = UUID.randomUUID();
        when(payments.countByPaymentMethodId(id)).thenReturn(1L);
        try (var context = new AnnotationConfigApplicationContext()) {
            context.registerBean(PaymentJpaRepository.class, () -> payments);
            context.register(
                    com.parsun.parsun_api.finance.treasury.payments.collection.infrastructure.persistence.queries.JpaPaymentMethodUsageQuery.class,
                    LocalPaymentMethodUsageGateway.class);
            context.refresh();
            assertTrue(context.getBean(PaymentMethodUsageGateway.class)
                    .hasAssociatedRecords(id));
            assertTrue(context.containsBean("paymentsPaymentMethodUsageQuery"));
        }
    }
}
