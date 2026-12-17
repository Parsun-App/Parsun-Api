use crate::features::procurement::purchases::application::returns::services::purchase_return_response_assembler::PurchaseReturnResponseAssembler;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_return_inventory_gateway::LocalPurchaseReturnInventoryGateway;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_return_projection_query_gateway::LocalPurchaseReturnProjectionQueryGateway;
use crate::features::procurement::purchases::infrastructure::persistence::adapters::postgres_purchase_return_repository::PostgresPurchaseReturnRepository;

pub fn repository() -> PostgresPurchaseReturnRepository {
    PostgresPurchaseReturnRepository::new()
}

pub fn projection_gateway() -> LocalPurchaseReturnProjectionQueryGateway {
    LocalPurchaseReturnProjectionQueryGateway::new()
}

pub fn inventory_gateway() -> LocalPurchaseReturnInventoryGateway {
    LocalPurchaseReturnInventoryGateway::new()
}

pub fn response_assembler() -> PurchaseReturnResponseAssembler<LocalPurchaseReturnProjectionQueryGateway> {
    PurchaseReturnResponseAssembler::new(projection_gateway())
}
