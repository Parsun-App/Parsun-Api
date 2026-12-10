package com.parsun.parsun_api.procurement.purchases.application.confirm.use_case;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;

import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseDetailResponse;
import com.parsun.parsun_api.procurement.purchases.application.services.PurchaseDetailResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.exceptions.PurchaseNotFoundException;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PaymentType;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import jakarta.transaction.Transactional;

import com.parsun.parsun_api.procurement.purchases.application.ports.out.InventoryGateway;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseActorGateway;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.SupplierCreditGateway;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLine;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLineAllocation;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLine;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLineAllocation;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import java.math.BigDecimal;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;

public class ConfirmPurchaseUseCase {

    private final PurchaseRepository purchaseRepository;
    private final InventoryGateway inventoryGateway;
    private final PurchaseDetailResponseAssembler responseAssembler;
    private final SupplierCreditGateway supplierCreditGateway;
    private final PurchaseActorGateway actorGateway;
    private final PurchaseReturnRepository purchaseReturnRepository;

    private final ActivityNotificationRecorder activityNotifications;

    public ConfirmPurchaseUseCase(PurchaseRepository purchaseRepository,
            InventoryGateway inventoryGateway,
            PurchaseDetailResponseAssembler responseAssembler,
            ActivityNotificationRecorder activityNotifications) {
        this(purchaseRepository, inventoryGateway, responseAssembler,
                activityNotifications, null, null, null);
    }

    public ConfirmPurchaseUseCase(PurchaseRepository purchaseRepository,
            InventoryGateway inventoryGateway,
            PurchaseDetailResponseAssembler responseAssembler,
            ActivityNotificationRecorder activityNotifications,
            SupplierCreditGateway supplierCreditGateway,
            PurchaseActorGateway actorGateway) {
        this(purchaseRepository, inventoryGateway, responseAssembler,
                activityNotifications, supplierCreditGateway, actorGateway,
                null);
    }

    public ConfirmPurchaseUseCase(PurchaseRepository purchaseRepository,
            InventoryGateway inventoryGateway,
            PurchaseDetailResponseAssembler responseAssembler,
            ActivityNotificationRecorder activityNotifications,
            SupplierCreditGateway supplierCreditGateway,
            PurchaseActorGateway actorGateway,
            PurchaseReturnRepository purchaseReturnRepository) {
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
        this.purchaseRepository = purchaseRepository;
        this.inventoryGateway = inventoryGateway;
        this.responseAssembler = responseAssembler;
        this.supplierCreditGateway = supplierCreditGateway;
        this.actorGateway = actorGateway;
        this.purchaseReturnRepository = purchaseReturnRepository;
    }

    @Transactional
    @Audited(module = "procurement", entityType = "PURCHASE", action = "CONFIRM")
    public PurchaseDetailResponse execute(UUID id) {
        return execute(id, null, null);
    }

    @Transactional
    @Audited(module = "procurement", entityType = "PURCHASE", action = "CONFIRM")
    public PurchaseDetailResponse execute(UUID id, String confirmationPassword,
            UUID authenticatedUserId) {
        Purchase purchase = purchaseRepository.findById(PurchaseId.of(id))
                .orElseThrow(() -> new PurchaseNotFoundException(id));

        authorizeCredit(purchase, confirmationPassword, authenticatedUserId);
        purchase.confirm();
        addStockFromPurchase(purchase);

        Purchase saved = purchaseRepository.save(purchase);
        activityNotifications.record(ActivityEvent.of("PURCHASES",
                "CONFIRM", "PURCHASE", saved.getId().value(),
                saved.getPurchaseNumber().value(), authenticatedUserId));
        return responseAssembler.toDetailResponse(saved);
    }

    private void authorizeCredit(Purchase purchase, String confirmationPassword,
            UUID authenticatedUserId) {
        if (purchase.getPaymentType() != PaymentType.CREDIT
                || supplierCreditGateway == null) {
            return;
        }
        boolean available = supplierCreditGateway.isCreditAvailable(
                purchase.getSupplierId(), purchase.getSubtotal());
        if (available) {
            return;
        }
        if (confirmationPassword == null || confirmationPassword.isBlank()) {
            throw new IllegalArgumentException(
                    "Se requiere contrasena para confirmar compras que exceden el limite de credito");
        }
        if (actorGateway == null || authenticatedUserId == null
                || !actorGateway.matchesPassword(authenticatedUserId,
                        confirmationPassword)) {
            throw new IllegalArgumentException("Contrasena incorrecta");
        }
    }


    private void addStockFromPurchase(Purchase purchase) {
        Map<String, BigDecimal> returned = returnedQuantities(
                purchase.getId().getValue());
        List<InventoryGateway.Allocation> allocations = new ArrayList<>();
        for (PurchaseLine line : purchase.getLines()) {
            for (PurchaseLineAllocation allocation : line.getAllocations()) {
                BigDecimal returnedQuantity = returned.getOrDefault(
                        key(line.getId().value(), allocation.getWarehouseId()),
                        BigDecimal.ZERO);
                BigDecimal net = allocation.getQuantity()
                        .subtract(returnedQuantity);
                if (net.signum() > 0) {
                    allocations.add(new InventoryGateway.Allocation(
                            allocation.getWarehouseId(), line.getProductId(),
                            net));
                }
            }
        }
        if (allocations.isEmpty()) {
            return;
        }
        inventoryGateway.receive(purchase.getId().getValue(),
                purchase.getPurchaseNumber().getValue(), allocations);
    }

    private Map<String, BigDecimal> returnedQuantities(UUID purchaseId) {
        Map<String, BigDecimal> quantities = new HashMap<>();
        if (purchaseReturnRepository == null) {
            return quantities;
        }
        for (PurchaseReturn purchaseReturn : purchaseReturnRepository
                .findByPurchaseId(purchaseId)) {
            for (PurchaseReturnLine line : purchaseReturn.getLines()) {
                for (PurchaseReturnLineAllocation allocation : line
                        .getAllocations()) {
                    quantities.merge(
                            key(line.getPurchaseLineId(),
                                    allocation.getWarehouseId()),
                            allocation.getAllocated(), BigDecimal::add);
                }
            }
        }
        return quantities;
    }

    private static String key(UUID purchaseLineId, UUID warehouseId) {
        return purchaseLineId + ":" + warehouseId;
    }
}
