package com.parsun.parsun_api.procurement.purchases.returns.application.create.use_case;

import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;
import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLine;
import com.parsun.parsun_api.procurement.purchases.domain.exceptions.PurchaseNotFoundException;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import com.parsun.parsun_api.procurement.purchases.returns.application.create.request.CreatePurchaseReturnRequest;
import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.mappers.PurchaseReturnMapper;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnInventoryGateway;
import com.parsun.parsun_api.procurement.purchases.returns.application.services.PurchaseReturnResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLine;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnNumber;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnType;
import jakarta.transaction.Transactional;

import java.math.BigDecimal;
import java.time.LocalDate;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.function.Function;
import java.util.stream.Collectors;

public class CreatePurchaseReturnUseCase {

    private final PurchaseReturnRepository returnRepository;
    private final PurchaseRepository purchaseRepository;
    private final PurchaseReturnResponseAssembler responses;
    private final PurchaseReturnInventoryGateway inventoryGateway;
    private final ActivityNotificationRecorder activityNotifications;

    public CreatePurchaseReturnUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseRepository purchaseRepository,
            PurchaseReturnResponseAssembler responses,
            PurchaseReturnInventoryGateway inventoryGateway,
            ActivityNotificationRecorder activityNotifications) {
        this.returnRepository = returnRepository;
        this.purchaseRepository = purchaseRepository;
        this.responses = responses;
        this.inventoryGateway = inventoryGateway;
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
    }

    @Transactional
    @Audited(module = "procurement", entityType = "PURCHASE", action = "CREATE")
    public PurchaseReturnResponse execute(CreatePurchaseReturnRequest request,
            UUID authenticatedUserId, String userName) {
        Purchase purchase = purchaseRepository
                .findById(PurchaseId.of(request.purchaseId()))
                .orElseThrow(() -> new PurchaseNotFoundException(
                        request.purchaseId()));

        if (!purchase.getStatus().canReturn()) {
            throw new IllegalStateException(
                    "Only sent or received purchases can be returned, current status: "
                            + purchase.getStatus());
        }

        Map<UUID, PurchaseLine> purchaseLines = purchase.getLines().stream()
                .collect(Collectors.toMap(line -> line.getId().value(),
                        Function.identity()));

        Map<UUID, BigDecimal> alreadyReturned = returnedQuantities(
                request.purchaseId());

        List<PurchaseReturnLine> lines = request.lines().stream()
                .map(PurchaseReturnMapper::toLine)
                .toList();

        validateLines(lines, purchaseLines, alreadyReturned);

        BigDecimal total = lines.stream().map(PurchaseReturnLine::getSubtotal)
                .reduce(BigDecimal.ZERO, BigDecimal::add);

        int year = LocalDate.now().getYear();
        int sequence = returnRepository.getNextSequenceForYear(year);
        PurchaseReturnNumber returnNumber = PurchaseReturnNumber.of(year,
                sequence);

        PurchaseReturn purchaseReturn = PurchaseReturn.create(returnNumber,
                purchase.getId().value(), purchase.getSupplierId(),
                PurchaseReturnType.valueOf(request.returnType()),
                request.reason(), total, lines, authenticatedUserId, userName);

        PurchaseReturn saved = returnRepository.save(purchaseReturn);

        if (purchase.getStatus().hasReceivedStock()) {
            inventoryGateway.deductStock(PurchaseReturnInventoryGateway.Command
                    .from(saved, userName));
        }

        purchase.registerReturn(total);
        purchaseRepository.save(purchase);

        activityNotifications.record(ActivityEvent.of("PURCHASES",
                "RETURN_CREATE", "PURCHASE", saved.getPurchaseId(),
                saved.getReturnNumber().value(), authenticatedUserId));
        return responses.toResponse(saved);
    }

    private Map<UUID, BigDecimal> returnedQuantities(UUID purchaseId) {
        Map<UUID, BigDecimal> quantities = new HashMap<>();
        for (PurchaseReturn existing : returnRepository
                .findByPurchaseId(purchaseId)) {
            for (PurchaseReturnLine line : existing.getLines()) {
                quantities.merge(line.getPurchaseLineId(), line.getQuantity(),
                        BigDecimal::add);
            }
        }
        return quantities;
    }

    private void validateLines(List<PurchaseReturnLine> lines,
            Map<UUID, PurchaseLine> purchaseLines,
            Map<UUID, BigDecimal> alreadyReturned) {
        for (PurchaseReturnLine line : lines) {
            PurchaseLine purchaseLine = purchaseLines
                    .get(line.getPurchaseLineId());
            if (purchaseLine == null) {
                throw new IllegalArgumentException(
                        "Purchase line not found: " + line.getPurchaseLineId());
            }
            if (!purchaseLine.getProductId().equals(line.getProductId())) {
                throw new IllegalArgumentException(
                        "Product does not belong to purchase line: "
                                + line.getPurchaseLineId());
            }
            BigDecimal returned = alreadyReturned
                    .getOrDefault(line.getPurchaseLineId(), BigDecimal.ZERO);
            BigDecimal available = purchaseLine.getQuantity().subtract(returned);
            if (line.getQuantity().compareTo(available) > 0) {
                throw new IllegalArgumentException(
                        "Return quantity exceeds available quantity for line "
                                + line.getPurchaseLineId() + ": available="
                                + available + ", requested="
                                + line.getQuantity());
            }
            if (line.allocatedTotal().compareTo(line.getQuantity()) != 0) {
                throw new IllegalArgumentException(
                        "Allocated quantity must equal returned quantity for line "
                                + line.getPurchaseLineId());
            }
        }
    }
}
