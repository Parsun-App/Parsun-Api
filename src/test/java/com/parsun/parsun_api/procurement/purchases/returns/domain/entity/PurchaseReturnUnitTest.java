package com.parsun.parsun_api.procurement.purchases.returns.domain.entity;

import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnNumber;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnType;
import org.junit.jupiter.api.Test;

import java.math.BigDecimal;
import java.util.List;
import java.util.UUID;

import static org.junit.jupiter.api.Assertions.*;

class PurchaseReturnUnitTest {

    private static final PurchaseReturnNumber NUMBER = PurchaseReturnNumber
            .of(2026, 1);

    @Test
    void should_CreatePurchaseReturn_When_TotalMatchesLines() {
        PurchaseReturnLine line = line("2", "10.00", "20.00");

        PurchaseReturn purchaseReturn = PurchaseReturn.create(NUMBER,
                UUID.randomUUID(), UUID.randomUUID(),
                PurchaseReturnType.MANUAL, "Defectuoso", new BigDecimal("20.00"),
                List.of(line), UUID.randomUUID(), "User");

        assertEquals(new BigDecimal("20.00"), purchaseReturn.getTotal());
        assertEquals(1, purchaseReturn.getLines().size());
        assertEquals(PurchaseReturnType.MANUAL,
                purchaseReturn.getReturnType());
    }

    @Test
    void should_ThrowException_When_TotalDoesNotMatchLines() {
        PurchaseReturnLine line = line("2", "10.00", "20.00");

        assertThrows(IllegalArgumentException.class,
                () -> PurchaseReturn.create(NUMBER, UUID.randomUUID(),
                        UUID.randomUUID(), PurchaseReturnType.MANUAL, "Motivo",
                        new BigDecimal("15.00"), List.of(line), UUID.randomUUID(),
                        "User"));
    }

    @Test
    void should_ThrowException_When_LinesAreEmpty() {
        assertThrows(IllegalArgumentException.class,
                () -> PurchaseReturn.create(NUMBER, UUID.randomUUID(),
                        UUID.randomUUID(), PurchaseReturnType.MANUAL, "Motivo",
                        BigDecimal.ZERO, List.of(), UUID.randomUUID(), "User"));
    }

    @Test
    void should_ThrowException_When_ReasonIsBlank() {
        PurchaseReturnLine line = line("1", "10.00", "10.00");

        assertThrows(IllegalArgumentException.class,
                () -> PurchaseReturn.create(NUMBER, UUID.randomUUID(),
                        UUID.randomUUID(), PurchaseReturnType.MANUAL, "   ",
                        new BigDecimal("10.00"), List.of(line), UUID.randomUUID(),
                        "User"));
    }

    private static PurchaseReturnLine line(String quantity, String unitCost,
            String subtotal) {
        BigDecimal qty = new BigDecimal(quantity);
        return PurchaseReturnLine.create(UUID.randomUUID(), UUID.randomUUID(),
                qty, new BigDecimal(unitCost), new BigDecimal(subtotal),
                List.of(PurchaseReturnLineAllocation.create(UUID.randomUUID(),
                        qty)));
    }
}
