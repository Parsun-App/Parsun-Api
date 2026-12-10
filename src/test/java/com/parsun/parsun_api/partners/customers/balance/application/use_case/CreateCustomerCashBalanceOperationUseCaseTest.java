package com.parsun.parsun_api.partners.customers.balance.application.use_case;

import com.parsun.parsun_api.partners.customers.balance.application.add.use_case.AddToCustomerBalanceUseCase;
import com.parsun.parsun_api.partners.customers.balance.application.advance.use_case.CreateCustomerAdvanceUseCase;
import com.parsun.parsun_api.partners.customers.balance.application.consume.use_case.ConsumeCustomerBalanceUseCase;
import com.parsun.parsun_api.partners.customers.balance.application.refund.use_case.RefundCustomerBalanceUseCase;

import com.parsun.parsun_api.partners.customers.balance.application.dto.response.CustomerBalanceMutationResponse;
import com.parsun.parsun_api.partners.customers.balance.application.dto.response.CustomerBalanceResponse;
import com.parsun.parsun_api.partners.customers.balance.domain.valueobjects.BalanceType;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;

import java.math.BigDecimal;
import java.util.UUID;

import static org.junit.jupiter.api.Assertions.assertSame;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

@ExtendWith(MockitoExtension.class)
class CreateCustomerCashBalanceOperationUseCaseTest {

    @Mock
    private AddToCustomerBalanceUseCase addToBalance;
    @Mock
    private ConsumeCustomerBalanceUseCase consumeBalance;

    private CreateCustomerAdvanceUseCase advanceUseCase;
    private RefundCustomerBalanceUseCase refundUseCase;
    private final UUID customerId = UUID.randomUUID();
    private final UUID userId = UUID.randomUUID();
    private final UUID paymentMethodId = UUID.randomUUID();
    private final UUID transactionId = UUID.randomUUID();

    @BeforeEach
    void setUp() {
        advanceUseCase = new CreateCustomerAdvanceUseCase(addToBalance,
                org.mockito.Mockito.mock(com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder.class));
        refundUseCase = new RefundCustomerBalanceUseCase(consumeBalance,
                org.mockito.Mockito.mock(com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder.class));
    }

    @Test
    void should_RecordAdvanceLinkedToBalanceTransaction() {
        CustomerBalanceResponse balance = new CustomerBalanceResponse(
                customerId, new BigDecimal("100.00"), null, null);
        when(addToBalance.executeWithTransaction(customerId,
                BalanceType.ADVANCED, new BigDecimal("100.00"),
                BalanceType.ADVANCED, null, "Anticipo", null, userId))
                .thenReturn(new CustomerBalanceMutationResponse(balance,
                        transactionId));

        var result = advanceUseCase.execute(customerId,
                new BigDecimal("100.00"), paymentMethodId, "Anticipo", userId);

        assertSame(balance, result);
        verify(addToBalance).executeWithTransaction(customerId,
                BalanceType.ADVANCED, new BigDecimal("100.00"),
                BalanceType.ADVANCED, null, "Anticipo", null, userId);
    }

    @Test
    void should_RecordRefundLinkedToBalanceTransaction() {
        CustomerBalanceResponse balance = new CustomerBalanceResponse(
                customerId, BigDecimal.ZERO, null, null);
        when(consumeBalance.executeWithTransaction(customerId,
                BalanceType.REFUND, new BigDecimal("75.00"), BalanceType.REFUND,
                null, "Devolución", null, userId))
                .thenReturn(new CustomerBalanceMutationResponse(balance,
                        transactionId));

        var result = refundUseCase.execute(customerId, new BigDecimal("75.00"),
                paymentMethodId, "Devolución", userId);

        assertSame(balance, result);
        verify(consumeBalance).executeWithTransaction(customerId,
                BalanceType.REFUND, new BigDecimal("75.00"), BalanceType.REFUND,
                null, "Devolución", null, userId);
    }
}
