package com.parsun.parsun_api.procurement.purchases.application.list.use_case;

import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.shared.domain.valueobjects.DocumentAction;
import org.junit.jupiter.api.Test;
import static org.mockito.Mockito.*;
import static org.junit.jupiter.api.Assertions.*;

class ListPurchasesActionFilterTest {
    private final PurchaseRepository repository = mock(
            PurchaseRepository.class);
    private final ListPurchasesUseCase useCase = new ListPurchasesUseCase(
            repository);

    @Test
    void shouldQueryDraftAndConfirmedPurchasesForCancellation() {
        useCase.execute(null, null, null, "ALL", null, null, "createdAt",
                "desc", DocumentAction.CANCEL);
        verify(repository).findAllWithFilters(null, null, null,
                java.util.List.of("DRAFT", "MANUFACTURING", "SENT",
                        "RECEIVING", "CONFIRMED", "PARTIALLY_PAID"),
                null, null, "createdAt", "desc");
    }

    @Test
    void shouldQueryDraftPurchasesForConfirmationAndEditing() {
        for (DocumentAction action : new DocumentAction[]{
                DocumentAction.CONFIRM, DocumentAction.EDIT}) {
            useCase.execute(null, null, null, null, null, null, "createdAt",
                    "desc", action);
        }
        verify(repository, times(2)).findAllWithFilters(null, null, null,
                java.util.List.of("DRAFT"), null, null, "createdAt", "desc");
    }

    @Test
    void shouldNotQueryAnIncompatibleStatus() {
        assertTrue(useCase.execute(null, null, null, "CANCELLED", null, null,
                "createdAt", "desc", DocumentAction.CANCEL).isEmpty());
        verifyNoInteractions(repository);
    }

    @Test
    void shouldDefaultToAllStatusesExceptConfirmed() {
        useCase.execute(null, null, null, null, null, null, "createdAt",
                "desc");

        verify(repository).findAllWithFilters(null, null, null,
                java.util.List.of("DRAFT", "MANUFACTURING", "SENT",
                        "RECEIVING", "PAID", "PARTIALLY_PAID", "OVERDUE",
                        "CANCELLED", "PARTIAL_RETURN", "FULLY_RETURNED"),
                null, null, "createdAt", "desc");
    }

    @Test
    void shouldAcceptCommaSeparatedStatuses() {
        useCase.execute(null, null, null, "DRAFT,MANUFACTURING", null, null,
                "createdAt", "desc");

        verify(repository).findAllWithFilters(null, null, null,
                java.util.List.of("DRAFT", "MANUFACTURING"), null, null,
                "createdAt", "desc");
    }
}
