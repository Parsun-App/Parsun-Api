use crate::features::procurement::purchases::application::ports::out::purchase_payment_query::PurchasePaymentQuery;
use crate::features::procurement::purchases::application::services::purchase_detail_response_assembler::PurchaseDetailResponseAssembler;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_actor_gateway_adapter::LocalPurchaseActorGatewayAdapter;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_payment_query::LocalPurchasePaymentQuery;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_product_catalog_gateway::LocalPurchaseProductCatalogGateway;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_product_gateway_adapter::LocalPurchaseProductGatewayAdapter;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_supplier_gateway_adapter::LocalPurchaseSupplierGatewayAdapter;
use crate::features::procurement::purchases::infrastructure::integration::local_purchase_warehouse_gateway_adapter::LocalPurchaseWarehouseGatewayAdapter;
use crate::features::procurement::purchases::infrastructure::integration::local_supplier_credit_gateway::LocalSupplierCreditGateway;
use crate::features::procurement::purchases::infrastructure::integration::warehouse_inventory_adapter::WarehouseInventoryAdapter;
use crate::features::procurement::purchases::infrastructure::persistence::adapters::purchase_repository_adapter::PurchaseRepositoryAdapter;

pub fn repository() -> PurchaseRepositoryAdapter {
    PurchaseRepositoryAdapter::new()
}

pub fn supplier_gateway() -> LocalPurchaseSupplierGatewayAdapter {
    LocalPurchaseSupplierGatewayAdapter::new()
}

pub fn product_gateway() -> LocalPurchaseProductGatewayAdapter {
    LocalPurchaseProductGatewayAdapter::new()
}

pub fn product_catalog_gateway() -> LocalPurchaseProductCatalogGateway {
    LocalPurchaseProductCatalogGateway::new()
}

pub fn actor_gateway() -> LocalPurchaseActorGatewayAdapter {
    LocalPurchaseActorGatewayAdapter::new()
}

pub fn warehouse_gateway() -> LocalPurchaseWarehouseGatewayAdapter {
    LocalPurchaseWarehouseGatewayAdapter::new()
}

pub fn payment_query() -> LocalPurchasePaymentQuery {
    LocalPurchasePaymentQuery::new()
}

pub fn supplier_credit_gateway() -> LocalSupplierCreditGateway {
    LocalSupplierCreditGateway::new()
}

pub fn inventory_gateway() -> WarehouseInventoryAdapter {
    WarehouseInventoryAdapter::new()
}

pub fn detail_response_assembler() -> PurchaseDetailResponseAssembler<
    LocalPurchaseWarehouseGatewayAdapter,
    LocalPurchasePaymentQuery,
> {
    PurchaseDetailResponseAssembler::new(warehouse_gateway(), LocalPurchasePaymentQuery::new())
}

pub fn has_payment_query() -> fn() -> LocalPurchasePaymentQuery {
    LocalPurchasePaymentQuery::new
}

pub fn _assert_payment_query_trait<T: PurchasePaymentQuery>() {}
