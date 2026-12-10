package com.parsun.parsun_api.procurement.purchases.returns.application.services;

import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnListResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.mappers.PurchaseReturnMapper;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnProjectionQueryGateway;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLineAllocation;

import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

public class PurchaseReturnResponseAssembler {

    private final PurchaseReturnProjectionQueryGateway projections;
    private final PurchaseReturnMapper mapper;

    public PurchaseReturnResponseAssembler(
            PurchaseReturnProjectionQueryGateway projections,
            PurchaseReturnMapper mapper) {
        this.projections = projections;
        this.mapper = mapper;
    }

    public PurchaseReturnResponse toResponse(PurchaseReturn purchaseReturn) {
        var purchase = projections.findPurchase(purchaseReturn.getPurchaseId())
                .orElse(null);
        Map<UUID, String> warehouseNames = purchaseReturn.getLines().stream()
                .flatMap(line -> line.getAllocations().stream())
                .map(PurchaseReturnLineAllocation::getWarehouseId).distinct()
                .map(id -> Map.entry(id,
                        projections.findWarehouseName(id).orElse("")))
                .collect(Collectors.toMap(Map.Entry::getKey,
                        Map.Entry::getValue));
        return mapper.toResponse(purchaseReturn, purchase, warehouseNames);
    }

    public PurchaseReturnListResponse toListResponse(
            PurchaseReturn purchaseReturn) {
        var purchase = projections.findPurchase(purchaseReturn.getPurchaseId())
                .orElse(null);
        return mapper.toListResponse(purchaseReturn, purchase);
    }
}
