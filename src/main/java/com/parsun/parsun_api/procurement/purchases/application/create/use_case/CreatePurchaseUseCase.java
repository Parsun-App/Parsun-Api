package com.parsun.parsun_api.procurement.purchases.application.create.use_case;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityEvent;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;

import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseProductGateway;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseSupplierGateway;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseActorGateway;

import com.parsun.parsun_api.procurement.purchases.application.create.request.CreatePurchaseRequest;
import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseDetailResponse;
import com.parsun.parsun_api.procurement.purchases.application.services.PurchaseDetailResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLine;
import com.parsun.parsun_api.procurement.purchases.domain.entity.PurchaseLineAllocation;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseNumber;
import jakarta.transaction.Transactional;

import java.time.LocalDate;
import java.util.List;
import java.util.UUID;
import com.parsun.parsun_api.platform.audit.application.ports.in.Audited;

public class CreatePurchaseUseCase {

    private final PurchaseRepository purchaseRepository;
    private final PurchaseSupplierGateway supplierGateway;
    private final PurchaseProductGateway productRepository;
    private final PurchaseActorGateway userRepository;
    private final PurchaseDetailResponseAssembler responseAssembler;

    private final ActivityNotificationRecorder activityNotifications;

    public CreatePurchaseUseCase(PurchaseRepository purchaseRepository,
            PurchaseSupplierGateway supplierGateway,
            PurchaseProductGateway productRepository,
            PurchaseActorGateway userRepository,
            PurchaseDetailResponseAssembler responseAssembler,
            ActivityNotificationRecorder activityNotifications) {
        this.activityNotifications = activityNotifications != null
                ? activityNotifications
                : ActivityNotificationRecorder.NONE;
        this.purchaseRepository = purchaseRepository;
        this.supplierGateway = supplierGateway;
        this.productRepository = productRepository;
        this.userRepository = userRepository;
        this.responseAssembler = responseAssembler;
    }

    @Transactional
    @Audited(module = "procurement", entityType = "PURCHASE", action = "CREATE")
    public PurchaseDetailResponse execute(CreatePurchaseRequest request,
            UUID authenticatedUserId) {
        PurchaseSupplierGateway.Entry supplier = supplierGateway
                .findById(request.supplierId())
                .orElseThrow(() -> new IllegalArgumentException(
                        "Supplier not found: " + request.supplierId()));

        PurchaseActorGateway.Entry user = userRepository
                .findById(authenticatedUserId)
                .orElseThrow(() -> new IllegalArgumentException(
                        "User not found: " + authenticatedUserId));

        List<PurchaseLine> lines = request.lines().stream().map(lineRequest -> {
            PurchaseProductGateway.Entry product = productRepository
                    .findById(lineRequest.productId())
                    .orElseThrow(() -> new IllegalArgumentException(
                            "Product not found: " + lineRequest.productId()));

            List<PurchaseLineAllocation> allocations = lineRequest
                    .warehouseAllocations().stream()
                    .map(a -> PurchaseLineAllocation.create(a.warehouseId(),
                            a.quantity()))
                    .toList();

            PurchaseLine line = PurchaseLine.create(product.id(),
                    product.name(), product.code(), lineRequest.quantity(),
                    lineRequest.unitCost(), allocations);
            line.applyLot(product.sellByLot(), product.lotType(),
                    product.unitsPerLot(),
                    product.sellByLot() && product.unitsPerLot() != null
                            ? lineRequest.quantity().multiply(java.math.BigDecimal
                                    .valueOf(product.unitsPerLot()))
                            : lineRequest.quantity());
            return line;
        }).toList();

        int year = LocalDate.now().getYear();
        int sequence = purchaseRepository.getNextSequenceForYear(year);
        PurchaseNumber purchaseNumber = PurchaseNumber.of(year, sequence);

        com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PaymentType paymentType = com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PaymentType
                .valueOf(request.paymentType().toUpperCase());
        LocalDate issueDate = request.issueDate() != null
                ? request.issueDate()
                : LocalDate.now();
        LocalDate dueDate = request.dueDate() != null
                ? request.dueDate()
                : issueDate.plusDays(
                        supplierGateway.creditDays(request.supplierId()));

        Purchase purchase = Purchase.create(purchaseNumber, supplier.id(),
                supplier.name(), supplier.rif(), user.id(), user.name(),
                paymentType, request.notes(), lines, issueDate, dueDate);

        Purchase saved = purchaseRepository.save(purchase);
        activityNotifications.record(ActivityEvent.of("PURCHASES",
                "CREATE", "PURCHASE", saved.getId().value(),
                saved.getPurchaseNumber().value(), null));
        return responseAssembler.toDetailResponse(saved);
    }
}
