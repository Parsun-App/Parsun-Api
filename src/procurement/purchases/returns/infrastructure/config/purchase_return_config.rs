use crate::procurement::purchases::returns::application::services::purchase_return_response_assembler::PurchaseReturnResponseAssembler;
use crate::procurement::purchases::returns::infrastructure::integration::local_purchase_return_inventory_gateway::LocalPurchaseReturnInventoryGateway;
use crate::procurement::purchases::returns::infrastructure::integration::local_purchase_return_projection_query_gateway::LocalPurchaseReturnProjectionQueryGateway;
use crate::procurement::purchases::returns::infrastructure::persistence::adapters::jpa_purchase_return_repository::JpaPurchaseReturnRepository;

pub fn repository() -> JpaPurchaseReturnRepository {
    JpaPurchaseReturnRepository::new()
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
