package com.parsun.parsun_api.procurement.purchases.returns.application.get.use_case;

import com.parsun.parsun_api.procurement.purchases.returns.application.dto.response.PurchaseReturnResponse;
import com.parsun.parsun_api.procurement.purchases.returns.application.services.PurchaseReturnResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.returns.domain.entity.PurchaseReturn;
import com.parsun.parsun_api.procurement.purchases.returns.domain.exceptions.PurchaseReturnNotFoundException;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import com.parsun.parsun_api.procurement.purchases.returns.domain.valueobjects.PurchaseReturnId;

import java.util.UUID;

public class GetPurchaseReturnByIdUseCase {

    private final PurchaseReturnRepository returnRepository;
    private final PurchaseReturnResponseAssembler responses;

    public GetPurchaseReturnByIdUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseReturnResponseAssembler responses) {
        this.returnRepository = returnRepository;
        this.responses = responses;
    }

    public PurchaseReturnResponse execute(UUID id) {
        PurchaseReturn purchaseReturn = returnRepository
                .findById(PurchaseReturnId.of(id))
                .orElseThrow(() -> new PurchaseReturnNotFoundException(id));
        return responses.toResponse(purchaseReturn);
    }
}
