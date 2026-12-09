package com.parsun.parsun_api.procurement.purchases.domain.entity;

import com.parsun.parsun_api.procurement.purchases.application.update.use_case.UpdatePurchaseUseCase;

import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseProductGateway;
import com.parsun.parsun_api.procurement.purchases.application.update.request.UpdatePurchaseRequest;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLine;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseNumber;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseWarehouseGateway;
import org.junit.jupiter.api.Test;
import java.math.BigDecimal;
import java.util.List;
import java.util.Optional;
import java.util.UUID;
import static org.junit.jupiter.api.Assertions.*;
import static org.mockito.Mockito.*;
import static org.mockito.ArgumentMatchers.any;

class UpdatePurchaseCatalogTest {
    @Test
    void shouldSnapshotProductIdentityAndPreserveRequestedCostAndQuantity() {
        var repository = mock(PurchaseRepository.class);
        var products = mock(PurchaseProductGateway.class);
        var id = UUID.randomUUID();
        var productId = UUID.randomUUID();
        var purchase = Purchase.create(PurchaseNumber.of(2026, 1),
                UUID.randomUUID(), "Supplier", "J-123", UUID.randomUUID(),
                "Operator", "old", List.of(PurchaseLine.create(productId, "Old",
                        "Old", BigDecimal.ONE, BigDecimal.TEN, List.of())));
        when(repository.findById(PurchaseId.of(id)))
                .thenReturn(Optional.of(purchase));
        when(products.findById(productId)).thenReturn(Optional.of(
                new PurchaseProductGateway.Entry(productId, "PRD-004", "Tea",
                        "UNIT", false, null, null)));
        when(repository.save(any()))
                .thenAnswer(invocation -> invocation.getArgument(0));
        var request = new UpdatePurchaseRequest("updated",
                List.of(new UpdatePurchaseRequest.LineRequest(productId,
                        new BigDecimal("2.50"), new BigDecimal("7.20"),
                        List.of())));
        var result = new UpdatePurchaseUseCase(repository, products,
                new com.parsun.parsun_api.procurement.purchases.application.services.PurchaseDetailResponseAssembler(
                        mock(PurchaseWarehouseGateway.class)), org.mockito.Mockito.mock(com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder.class))
                .execute(id, request);
        assertEquals("updated", result.notes());
        assertEquals("Tea", result.lines().getFirst().productName());
        assertEquals("PRD-004", result.lines().getFirst().productCode());
        assertEquals(new BigDecimal("2.50"),
                result.lines().getFirst().quantity());
        assertEquals(new BigDecimal("7.20"),
                result.lines().getFirst().unitCost());
        assertEquals(new BigDecimal("18.0000"), result.subtotal());
    }

    @Test
    void shouldRejectMissingProductBeforeMutatingPurchase() {
        var repository = mock(PurchaseRepository.class);
        var products = mock(PurchaseProductGateway.class);
        var id = UUID.randomUUID();
        var productId = UUID.randomUUID();
        var purchase = Purchase.create(PurchaseNumber.of(2026, 1),
                UUID.randomUUID(), "Supplier", "J-123", UUID.randomUUID(),
                "Operator", "old", List.of(PurchaseLine.create(productId, "Old",
                        "Old", BigDecimal.ONE, BigDecimal.TEN, List.of())));
        when(repository.findById(PurchaseId.of(id)))
                .thenReturn(Optional.of(purchase));
        var request = new UpdatePurchaseRequest("changed",
                List.of(new UpdatePurchaseRequest.LineRequest(productId,
                        BigDecimal.TEN, BigDecimal.ONE, List.of())));
        var exception = assertThrows(IllegalArgumentException.class,
                () -> new UpdatePurchaseUseCase(repository, products,
                        new com.parsun.parsun_api.procurement.purchases.application.services.PurchaseDetailResponseAssembler(
                                mock(PurchaseWarehouseGateway.class)), org.mockito.Mockito.mock(com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder.class))
                        .execute(id, request));
        assertEquals("Product not found: " + productId, exception.getMessage());
        assertEquals("old", purchase.getNotes());
        assertEquals("Old", purchase.getLines().getFirst().getProductName());
        verify(repository, never()).save(any());
    }
}
