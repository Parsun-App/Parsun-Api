package com.parsun.parsun_api.finance.treasury.payments.collection.application.create.use_case;

import com.parsun.parsun_api.finance.treasury.payments.collection.application.ports.out.PaymentActorGateway;
import com.parsun.parsun_api.finance.treasury.payments.collection.application.ports.out.PaymentCustomerGateway;
import com.parsun.parsun_api.finance.treasury.payments.collection.application.ports.out.PaymentInvoiceGateway;
import com.parsun.parsun_api.finance.treasury.payments.collection.application.create.request.CreatePaymentRequest;
import com.parsun.parsun_api.finance.treasury.payments.collection.domain.entity.Payment;
import com.parsun.parsun_api.finance.treasury.payments.collection.domain.repository.PaymentRepository;
import com.parsun.parsun_api.finance.treasury.payments.collection.domain.valueobjects.PaymentStatus;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.Optional;
import java.util.UUID;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
@DisplayName("CreatePaymentUseCase Unit Tests")
class CreatePaymentUseCaseUnitTest {

    @Mock
    private PaymentRepository paymentRepository;

    @Mock
    private PaymentCustomerGateway customerRepository;

    @Mock
    private PaymentActorGateway userRepository;

    @Mock
    private PaymentInvoiceGateway invoices;

    private CreatePaymentUseCase useCase;

    private final UUID customerId = UUID.randomUUID();
    private final UUID userId = UUID.randomUUID();
    private final UUID paymentMethodId = UUID.randomUUID();
    private final UUID invoiceId = UUID.randomUUID();

    @BeforeEach
    void setUp() {
        useCase = new CreatePaymentUseCase(paymentRepository,
                customerRepository, userRepository, invoices, org.mockito.Mockito.mock(com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder.class));

        when(customerRepository.exists(customerId)).thenReturn(true);
        when(userRepository.findName(userId))
                .thenReturn(Optional.of("Test User"));
        when(invoices.findById(invoiceId)).thenReturn(Optional.of(
                new PaymentInvoiceGateway.InvoiceSnapshot(invoiceId, customerId,
                        "INV-2026-00001", new BigDecimal("100.00"))));
    }

    @Test
    void should_CreateRefund_When_CustomerHasRefundableBalance() {
        CreatePaymentRequest request = refundRequest(new BigDecimal("50.00"));
        when(paymentRepository.getRefundableAmountByCustomerId(customerId))
                .thenReturn(new BigDecimal("100.00"));
        when(paymentRepository
                .getNextSequenceForYear(LocalDate.now().getYear()))
                .thenReturn(1);
        when(paymentRepository.save(any(Payment.class)))
                .thenAnswer(invocation -> invocation.getArgument(0));

        var response = useCase.execute(request, userId);

        assertEquals(PaymentStatus.REFUND.name(), response.status());
        assertEquals(new BigDecimal("50.00"), response.amount());
        verify(paymentRepository).getRefundableAmountByCustomerId(customerId);
    }

    @Test
    void should_Throw_When_RefundCustomerHasNoAppliedPayments() {
        CreatePaymentRequest request = refundRequest(new BigDecimal("50.00"));
        when(paymentRepository.getRefundableAmountByCustomerId(customerId))
                .thenReturn(BigDecimal.ZERO);

        IllegalArgumentException exception = assertThrows(
                IllegalArgumentException.class,
                () -> useCase.execute(request, userId));

        assertEquals(
                "Cannot create a refund because the customer has no applied payments",
                exception.getMessage());
    }

    @Test
    void should_Throw_When_RefundExceedsRefundableBalance() {
        CreatePaymentRequest request = refundRequest(new BigDecimal("150.00"));
        when(paymentRepository.getRefundableAmountByCustomerId(customerId))
                .thenReturn(new BigDecimal("100.00"));

        IllegalArgumentException exception = assertThrows(
                IllegalArgumentException.class,
                () -> useCase.execute(request, userId));

        assertEquals(
                "Refund amount cannot exceed customer's refundable balance",
                exception.getMessage());
    }

    private CreatePaymentRequest refundRequest(BigDecimal amount) {
        return new CreatePaymentRequest(customerId, PaymentStatus.REFUND.name(),
                amount, paymentMethodId, "REFUND-001", LocalDate.now(),
                "Devolucion por cualquier concepto", invoiceId, null);
    }

    private CreatePaymentRequest paymentRequest(PaymentStatus status) {
        return new CreatePaymentRequest(customerId, status.name(),
                new BigDecimal("50.00"), paymentMethodId, "PAYMENT-001",
                LocalDate.now(), "Pago de prueba", invoiceId, null);
    }
}
