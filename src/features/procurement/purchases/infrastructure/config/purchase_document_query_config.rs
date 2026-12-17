use crate::features::procurement::purchases::infrastructure::integration::local_purchase_actor_gateway_adapter::LocalPurchaseActorGatewayAdapter;
use crate::features::procurement::purchases::infrastructure::persistence::adapters::purchase_repository_adapter::PurchaseRepositoryAdapter;

pub fn repository() -> PurchaseRepositoryAdapter {
    PurchaseRepositoryAdapter::new()
}

pub fn local_actor_gateway() -> LocalPurchaseActorGatewayAdapter {
    LocalPurchaseActorGatewayAdapter::new()
}
