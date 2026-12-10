package com.parsun.parsun_api.procurement.purchases.returns.infrastructure.config;

import com.parsun.parsun_api.platform.notifications.application.ports.in.ActivityNotificationRecorder;
import com.parsun.parsun_api.procurement.purchases.domain.repository.PurchaseRepository;
import com.parsun.parsun_api.procurement.purchases.returns.application.create.use_case.CreatePurchaseReturnUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.delete.use_case.DeletePurchaseReturnUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.get.use_case.GetPurchaseReturnByIdUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.list.use_case.ListPurchaseReturnsUseCase;
import com.parsun.parsun_api.procurement.purchases.returns.application.mappers.PurchaseReturnMapper;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnInventoryGateway;
import com.parsun.parsun_api.procurement.purchases.returns.application.ports.out.PurchaseReturnProjectionQueryGateway;
import com.parsun.parsun_api.procurement.purchases.returns.application.services.PurchaseReturnResponseAssembler;
import com.parsun.parsun_api.procurement.purchases.returns.domain.repository.PurchaseReturnRepository;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class PurchaseReturnConfig {

    @Bean
    public PurchaseReturnMapper purchaseReturnMapper() {
        return new PurchaseReturnMapper();
    }

    @Bean
    public PurchaseReturnResponseAssembler purchaseReturnResponseAssembler(
            PurchaseReturnProjectionQueryGateway projections,
            PurchaseReturnMapper mapper) {
        return new PurchaseReturnResponseAssembler(projections, mapper);
    }

    @Bean
    public CreatePurchaseReturnUseCase createPurchaseReturnUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseRepository purchaseRepository,
            PurchaseReturnResponseAssembler responses,
            PurchaseReturnInventoryGateway inventoryGateway,
            ActivityNotificationRecorder activityNotifications) {
        return new CreatePurchaseReturnUseCase(returnRepository,
                purchaseRepository, responses, inventoryGateway,
                activityNotifications);
    }

    @Bean
    public GetPurchaseReturnByIdUseCase getPurchaseReturnByIdUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseReturnResponseAssembler responses) {
        return new GetPurchaseReturnByIdUseCase(returnRepository, responses);
    }

    @Bean
    public ListPurchaseReturnsUseCase listPurchaseReturnsUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseReturnResponseAssembler responses) {
        return new ListPurchaseReturnsUseCase(returnRepository, responses);
    }

    @Bean
    public DeletePurchaseReturnUseCase deletePurchaseReturnUseCase(
            PurchaseReturnRepository returnRepository,
            PurchaseRepository purchaseRepository,
            PurchaseReturnInventoryGateway inventoryGateway,
            ActivityNotificationRecorder activityNotifications) {
        return new DeletePurchaseReturnUseCase(returnRepository,
                purchaseRepository, inventoryGateway, activityNotifications);
    }
}
