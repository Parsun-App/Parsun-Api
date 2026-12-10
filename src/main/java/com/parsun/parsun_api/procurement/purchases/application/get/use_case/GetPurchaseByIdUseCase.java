package com.parsun.parsun_api.procurement.purchases.application.get.use_case;

import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseWarehouseGateway;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseWarehouseGateway.Warehouse;
import com.parsun.parsun_api.procurement.purchases.application.ports.out.PurchaseWarehouseGateway.Stock;

import com.parsun.parsun_api.procurement.purchases.application.dto.response.PurchaseDetailResponse;
import com.parsun.parsun_api.procurement.purchases.application.mappers.PurchaseMapper;
import com.parsun.parsun_api.procurement.purchases.domain.entity.Purchase;
import com.parsun.parsun_api.procurement.purchases.domain.exceptions.PurchaseNotFoundException;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.domain.valueobjects.PurchaseId;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturnLine;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import java.math.BigDecimal;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.stream.Collectors;

public class GetPurchaseByIdUseCase {

    private final PurchaseRepository purchaseRepository;
    private final PurchaseWarehouseGateway warehouseRepository;
    private final PurchaseReturnRepository purchaseReturnRepository;

    public GetPurchaseByIdUseCase(PurchaseRepository purchaseRepository,
            PurchaseWarehouseGateway warehouseRepository,
            PurchaseReturnRepository purchaseReturnRepository) {
        this.purchaseRepository = purchaseRepository;
        this.warehouseRepository = warehouseRepository;
        this.purchaseReturnRepository = purchaseReturnRepository;
    }

    public PurchaseDetailResponse execute(UUID id) {
        Purchase purchase = purchaseRepository.findById(PurchaseId.of(id))
                .orElseThrow(() -> new PurchaseNotFoundException(id));

        Map<UUID, Warehouse> allWarehouses = warehouseRepository
                .activeWarehouses().stream()
                .collect(Collectors.toMap(Warehouse::id, w -> w));

        Map<UUID, List<Stock>> stockByProductId = purchase.getLines().stream()
                .collect(Collectors.toMap(line -> line.getProductId(),
                        line -> warehouseRepository
                                .findByProductId(line.getProductId()),
                        (a, b) -> a));

        Map<UUID, BigDecimal> returnedByLine = new HashMap<>();
        for (PurchaseReturn purchaseReturn : purchaseReturnRepository
                .findByPurchaseId(id)) {
            for (PurchaseReturnLine line : purchaseReturn.getLines()) {
                returnedByLine.merge(line.getPurchaseLineId(),
                        line.getQuantity(), BigDecimal::add);
            }
        }

        return PurchaseMapper.toDetailResponse(purchase, allWarehouses,
                stockByProductId, BigDecimal.ZERO, returnedByLine);
    }
}
