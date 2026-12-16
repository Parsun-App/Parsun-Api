use crate::procurement::purchases::infrastructure::persistence::adapters::purchase_repository_adapter::PurchaseRepositoryAdapter;

pub fn repository() -> PurchaseRepositoryAdapter {
    PurchaseRepositoryAdapter::new()
}
