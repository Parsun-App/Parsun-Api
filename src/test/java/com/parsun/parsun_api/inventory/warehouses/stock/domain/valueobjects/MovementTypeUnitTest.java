package com.parsun.parsun_api.inventory.warehouses.stock.domain.valueobjects;

import com.parsun.parsun_api.inventory.warehouses.stock.domain.valueobjects.MovementType;

import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;

import static org.junit.jupiter.api.Assertions.*;

@DisplayName("MovementType Enum Unit Tests")
class MovementTypeUnitTest {

    @Test
    @DisplayName("ENTRY enum value exists")
    void shouldHaveEntryValue() {
        assertNotNull(MovementType.valueOf("ENTRY"));
        assertEquals(MovementType.ENTRY, MovementType.valueOf("ENTRY"));
    }

    @Test
    @DisplayName("EXIT enum value exists")
    void shouldHaveExitValue() {
        assertNotNull(MovementType.valueOf("EXIT"));
        assertEquals(MovementType.EXIT, MovementType.valueOf("EXIT"));
    }

    @Test
    @DisplayName("ADJUSTMENT enum value exists")
    void shouldHaveAdjustmentValue() {
        assertNotNull(MovementType.valueOf("ADJUSTMENT"));
        assertEquals(MovementType.ADJUSTMENT,
                MovementType.valueOf("ADJUSTMENT"));
    }

    @Test
    @DisplayName("TRANSFER_IN enum value exists")
    void shouldHaveTransferInValue() {
        assertNotNull(MovementType.valueOf("TRANSFER_IN"));
        assertEquals(MovementType.TRANSFER_IN,
                MovementType.valueOf("TRANSFER_IN"));
    }

    @Test
    @DisplayName("TRANSFER_OUT enum value exists")
    void shouldHaveTransferOutValue() {
        assertNotNull(MovementType.valueOf("TRANSFER_OUT"));
        assertEquals(MovementType.TRANSFER_OUT,
                MovementType.valueOf("TRANSFER_OUT"));
    }

    @Test
    @DisplayName("COMPONENT_EXIT enum value exists")
    void shouldHaveComponentExitValue() {
        assertNotNull(MovementType.valueOf("COMPONENT_EXIT"));
        assertEquals(MovementType.COMPONENT_EXIT,
                MovementType.valueOf("COMPONENT_EXIT"));
    }

    @Test
    @DisplayName("RETURN_ENTRY enum value exists")
    void shouldHaveReturnEntryValue() {
        assertNotNull(MovementType.valueOf("RETURN_ENTRY"));
        assertEquals(MovementType.RETURN_ENTRY,
                MovementType.valueOf("RETURN_ENTRY"));
    }

    @Test
    @DisplayName("CANCEL_ENTRY enum value exists")
    void shouldHaveCancelEntryValue() {
        assertNotNull(MovementType.valueOf("CANCEL_ENTRY"));
        assertEquals(MovementType.CANCEL_ENTRY,
                MovementType.valueOf("CANCEL_ENTRY"));
    }

    @Test
    @DisplayName("SALE_EXIT enum value exists")
    void shouldHaveSaleExitValue() {
        assertNotNull(MovementType.valueOf("SALE_EXIT"));
        assertEquals(MovementType.SALE_EXIT, MovementType.valueOf("SALE_EXIT"));
    }

    @Test
    @DisplayName("PURCHASE_RETURN_EXIT enum value exists")
    void shouldHavePurchaseReturnExitValue() {
        assertNotNull(MovementType.valueOf("PURCHASE_RETURN_EXIT"));
        assertEquals(MovementType.PURCHASE_RETURN_EXIT,
                MovementType.valueOf("PURCHASE_RETURN_EXIT"));
        assertTrue(MovementType.PURCHASE_RETURN_EXIT.isExit());
        assertFalse(MovementType.PURCHASE_RETURN_EXIT.isEntry());
    }

    @Test
    @DisplayName("values() returns 10 items")
    void shouldHaveTenValues() {
        MovementType[] values = MovementType.values();
        assertEquals(10, values.length);
    }

    @Test
    @DisplayName("entry movements are classified as increments")
    void shouldClassifyEntryMovements() {
        assertTrue(MovementType.ENTRY.isEntry());
        assertTrue(MovementType.TRANSFER_IN.isEntry());
        assertTrue(MovementType.RETURN_ENTRY.isEntry());
        assertTrue(MovementType.CANCEL_ENTRY.isEntry());

        assertFalse(MovementType.ENTRY.isExit());
        assertFalse(MovementType.TRANSFER_IN.isExit());
        assertFalse(MovementType.RETURN_ENTRY.isExit());
        assertFalse(MovementType.CANCEL_ENTRY.isExit());
    }

    @Test
    @DisplayName("exit movements are classified as decrements")
    void shouldClassifyExitMovements() {
        assertTrue(MovementType.EXIT.isExit());
        assertTrue(MovementType.TRANSFER_OUT.isExit());
        assertTrue(MovementType.COMPONENT_EXIT.isExit());
        assertTrue(MovementType.SALE_EXIT.isExit());

        assertFalse(MovementType.EXIT.isEntry());
        assertFalse(MovementType.TRANSFER_OUT.isEntry());
        assertFalse(MovementType.COMPONENT_EXIT.isEntry());
        assertFalse(MovementType.SALE_EXIT.isEntry());
    }

    @Test
    @DisplayName("adjustments are neither an entry nor an exit")
    void shouldNotClassifyAdjustments() {
        assertFalse(MovementType.ADJUSTMENT.isEntry());
        assertFalse(MovementType.ADJUSTMENT.isExit());
    }
}
