package com.parsun.parsun_api.procurement.purchases.application.fulfillment.use_case;

import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;
import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseDetailResponse;
import com.parsun.parsun_api.procurement.purchases.application.fulfillment.model.PurchaseFulfillmentStage;
import com.parsun.parsun_api.procurement.purchases.application.services.PurchaseDetailResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.exceptions.PurchaseNotFoundException;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import jakarta.transaction.Transactional;

import java.util.UUID;

public class AdvancePurchaseFulfillmentUseCase {

    private final PurchaseRepository purchaseRepository;
    private final PurchaseDetailResponseAssembler responseAssembler;
    private final ActivityNotificationRecorder activityNotifications;

    public AdvancePurchaseFulfillmentUseCase(
            PurchaseRepository purchaseRepository,
            PurchaseDetailResponseAssembler responseAssembler,
            ActivityNotificationRecorder activityNotifications) {
        this.purchaseRepository = purchaseRepository;
        this.responseAssembler = responseAssembler;
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
    }

    @Transactional
    @Audited(module = "procurement", entityType = "PURCHASE", action = "EDIT")
    public PurchaseDetailResponse execute(UUID id, PurchaseFulfillmentStage stage,
            UUID authenticatedUserId) {
        Purchase purchase = purchaseRepository.findById(PurchaseId.of(id))
                .orElseThrow(() -> new PurchaseNotFoundException(id));

        switch (stage) {
            case MANUFACTURING -> purchase.markManufacturing();
            case SENT -> purchase.markSent();
            case RECEIVING -> purchase.startReceiving();
        }

        Purchase saved = purchaseRepository.save(purchase);
        activityNotifications.record(ActivityEvent.of("PURCHASES",
                stage.name(), "PURCHASE", saved.getId().value(),
                saved.getPurchaseNumber().value(), authenticatedUserId));
        return responseAssembler.toDetailResponse(saved);
    }
}
