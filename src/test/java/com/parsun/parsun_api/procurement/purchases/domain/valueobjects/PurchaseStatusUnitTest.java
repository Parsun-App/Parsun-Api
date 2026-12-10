package com.parsun.parsun_api.procurement.purchases.domain.valueobjects;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

@DisplayName("PurchaseStatus Value Object Unit Tests")
class PurchaseStatusUnitTest {

    @Test
    void should_HaveAllExpectedEnumValues() {
        PurchaseStatus[] values = PurchaseStatus.values();

        assertEquals(11, values.length);
        assertNotNull(PurchaseStatus.valueOf("DRAFT"));
        assertNotNull(PurchaseStatus.valueOf("MANUFACTURING"));
        assertNotNull(PurchaseStatus.valueOf("SENT"));
        assertNotNull(PurchaseStatus.valueOf("RECEIVING"));
        assertNotNull(PurchaseStatus.valueOf("CONFIRMED"));
        assertNotNull(PurchaseStatus.valueOf("PAID"));
        assertNotNull(PurchaseStatus.valueOf("PARTIALLY_PAID"));
        assertNotNull(PurchaseStatus.valueOf("OVERDUE"));
        assertNotNull(PurchaseStatus.valueOf("CANCELLED"));
        assertNotNull(PurchaseStatus.valueOf("PARTIAL_RETURN"));
        assertNotNull(PurchaseStatus.valueOf("FULLY_RETURNED"));
    }

    @Test
    void should_ReturnDraft_When_ValueOfDraft() {
        assertEquals(PurchaseStatus.DRAFT, PurchaseStatus.valueOf("DRAFT"));
    }

    @Test
    void should_ReturnConfirmed_When_ValueOfConfirmed() {
        assertEquals(PurchaseStatus.CONFIRMED,
                PurchaseStatus.valueOf("CONFIRMED"));
    }

    @Test
    void should_ReturnCancelled_When_ValueOfCancelled() {
        assertEquals(PurchaseStatus.CANCELLED,
                PurchaseStatus.valueOf("CANCELLED"));
    }

    @Test
    void should_ThrowException_When_InvalidStatusName() {
        assertThrows(IllegalArgumentException.class,
                () -> PurchaseStatus.valueOf("INVALID"));
    }
}
