package com.parsun.parsun_api.sales.invoices.credit_notes.infrastructure.integration;

import com.parsun.parsun_api.partners.customers.balance.application.ports.in.CreditNoteBalanceApi;
import org.junit.jupiter.api.Test;

import java.math.BigDecimal;
import java.util.UUID;

import static org.mockito.Mockito.*;

class LocalCreditNoteEffectsGatewayTest {
    @Test
    void whenRecordingCreditNoteEffects_thenDelegatesCustomerCredit() {
        CreditNoteBalanceApi balances = mock(CreditNoteBalanceApi.class);
        LocalCreditNoteEffectsGateway gateway = new LocalCreditNoteEffectsGateway(
                balances);
        UUID customerId = UUID.randomUUID();
        UUID noteId = UUID.randomUUID();
        UUID userId = UUID.randomUUID();

        gateway.addCustomerCredit(customerId, new BigDecimal("5.00"), noteId,
                "CN-2026-1", "FAC-1", userId);

        verify(balances).addCredit(customerId, new BigDecimal("5.00"), noteId,
                "CN-2026-1", "FAC-1", userId);
    }
}
