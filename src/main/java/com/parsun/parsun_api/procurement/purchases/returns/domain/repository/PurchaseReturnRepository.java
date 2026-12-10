package com.parsun.parsun_api.procurement.purchases.returns.domain.repository;

import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnId;
import com.parsun.parsun_api.shared.dto.PageResponse;

import java.time.LocalDate;
import java.util.List;
import java.util.Optional;
import java.util.UUID;

public interface PurchaseReturnRepository {

    PurchaseReturn save(PurchaseReturn purchaseReturn);

    Optional<PurchaseReturn> findById(PurchaseReturnId id);

    List<PurchaseReturn> findByPurchaseId(UUID purchaseId);

    PageResponse<PurchaseReturn> findPageWithFilters(LocalDate dateFrom,
            LocalDate dateTo, UUID supplierId, UUID purchaseId, String search,
            String returnType, int page, int size, String orderBy,
            String orderDir);

    void delete(PurchaseReturnId id);

    int getNextSequenceForYear(int year);

    long countByPurchaseReturnNumber(String returnNumber);
}
