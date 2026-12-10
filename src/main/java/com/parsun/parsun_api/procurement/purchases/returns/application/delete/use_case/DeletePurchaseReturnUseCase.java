package com.parsun.parsun_api.procurement.purchases.returns.application.delete.use_case;

import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.exceptions.PurchaseNotFoundException;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnInventoryGateway;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.exceptions.PurchaseReturnNotFoundException;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnId;
import jakarta.transaction.Transactional;

import java.util.UUID;

public class DeletePurchaseReturnUseCase {

    private final PurchaseReturnRepository returnRepository;
    private final PurchaseRepository purchaseRepository;
    private final PurchaseReturnInventoryGateway inventoryGateway;
    private final ActivityNotificationRecorder activityNotifications;

    public DeletePurchaseReturnUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseRepository purchaseRepository,
            PurchaseReturnInventoryGateway inventoryGateway,
            ActivityNotificationRecorder activityNotifications) {
        this.returnRepository = returnRepository;
        this.purchaseRepository = purchaseRepository;
        this.inventoryGateway = inventoryGateway;
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
    }

    @Transactional
    @Audited(module = "procurement", entityType = "PURCHASE", action = "DELETE")
    public void execute(UUID id, UUID authenticatedUserId, String userName) {
        PurchaseReturnId returnId = PurchaseReturnId.of(id);
        PurchaseReturn purchaseReturn = returnRepository.findById(returnId)
                .orElseThrow(() -> new PurchaseReturnNotFoundException(id));

        Purchase purchase = purchaseRepository
                .findById(PurchaseId.of(purchaseReturn.getPurchaseId()))
                .orElseThrow(() -> new PurchaseNotFoundException(
                        purchaseReturn.getPurchaseId()));

        if (deductedStockAtCreation(purchase, purchaseReturn)) {
            inventoryGateway.restoreStock(PurchaseReturnInventoryGateway.Command
                    .from(purchaseReturn, userName));
        }

        purchase.removeReturn(purchaseReturn.getTotal());
        purchaseRepository.save(purchase);

        activityNotifications.record(ActivityEvent.of("PURCHASES",
                "RETURN_DELETE", "PURCHASE", purchaseReturn.getPurchaseId(),
                purchaseReturn.getReturnNumber().value(),
                authenticatedUserId));
        returnRepository.delete(returnId);
    }

    private boolean deductedStockAtCreation(Purchase purchase,
            PurchaseReturn purchaseReturn) {
        if (!purchase.getStatus().hasReceivedStock()) {
            return false;
        }
        java.time.LocalDateTime confirmedAt = purchase.getConfirmedAt();
        return confirmedAt == null
                || purchaseReturn.getCreatedAt().isAfter(confirmedAt);
    }
}
