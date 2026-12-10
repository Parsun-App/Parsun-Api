package com.parsun.parsun_api.sales.invoices.credit_notes.infrastructure.integration;

import com.parsun.parsun_api.sales.invoices.credit_notes.application.ports.out.CreditNoteEffectsGateway;
import com.parsun.parsun_api.partners.customers.balance.application.ports.in.CreditNoteBalanceApi;
import org.springframework.stereotype.Component;

import java.math.BigDecimal;
import java.util.UUID;

@Component
public class LocalCreditNoteEffectsGateway implements CreditNoteEffectsGateway {
    private final CreditNoteBalanceApi balances;

    public LocalCreditNoteEffectsGateway(CreditNoteBalanceApi balances) {
        this.balances = balances;
    }

    @Override
    public void addCustomerCredit(UUID customerId, BigDecimal amount,
            UUID noteId, String noteNumber, String invoiceNumber,
            UUID authenticatedUserId) {
        balances.addCredit(customerId, amount, noteId, noteNumber,
                invoiceNumber, authenticatedUserId);
    }
}
