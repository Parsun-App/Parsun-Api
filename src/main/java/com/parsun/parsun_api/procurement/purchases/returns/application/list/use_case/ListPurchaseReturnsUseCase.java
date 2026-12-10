package com.parsun.parsun_api.procurement.purchases.returns.application.list.use_case;

import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnListResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.services.PurchaseReturnResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import com.parsun.parsun_api.shared.dto.PageResponse;

import java.time.LocalDate;
import java.util.List;
import java.util.UUID;

public class ListPurchaseReturnsUseCase {

    private final PurchaseReturnRepository returnRepository;
    private final PurchaseReturnResponseAssembler responses;

    public ListPurchaseReturnsUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseReturnResponseAssembler responses) {
        this.returnRepository = returnRepository;
        this.responses = responses;
    }

    public PageResponse<PurchaseReturnListResponse> executePage(
            LocalDate dateFrom, LocalDate dateTo, UUID supplierId,
            UUID purchaseId, String search, String returnType, int page,
            int size, String orderBy, String orderDir) {
        PageResponse<PurchaseReturn> returns = returnRepository
                .findPageWithFilters(dateFrom, dateTo, supplierId, purchaseId,
                        search, returnType, page, size, orderBy, orderDir);
        List<PurchaseReturnListResponse> content = returns.content().stream()
                .map(responses::toListResponse).toList();
        return new PageResponse<>(content, returns.totalElements(),
                returns.totalPages(), returns.size(), returns.number(),
                returns.first(), returns.last(), content.isEmpty());
    }
}
