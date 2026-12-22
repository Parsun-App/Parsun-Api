use app::features::portal::application::domain::entity::{OrderProductInfo, Product};
use app::features::portal::application::domain::repository::ProductRepository;
use app::features::portal::application::domain::services::portal_authorization_service::PortalAuthorizationService;
use app::features::portal::application::exceptions::portal_exception::PortalError;
use laravel::numeric::Decimal;
use uuid::Uuid;

struct FakeProducts {
    accessible: bool,
}

impl ProductRepository for FakeProducts {
    async fn product_accessible(&self, _customer_id: Uuid, _product_id: Uuid) -> Result<bool, PortalError> {
        Ok(self.accessible)
    }
    async fn list_products(
        &self,
        _customer_id: Uuid,
        _search: Option<&str>,
        _category_id: Option<Uuid>,
        _page: i64,
        _size: i64,
    ) -> Result<(Vec<Product>, i64), PortalError> {
        Ok((Vec::new(), 0))
    }
    async fn find_product_for_order(&self, _product_id: Uuid) -> Result<Option<OrderProductInfo>, PortalError> {
        Ok(None)
    }
    async fn list_catalog_products(
        &self,
        _customer_id: Uuid,
        _category_ids: Option<&[Uuid]>,
    ) -> Result<Vec<Product>, PortalError> {
        Ok(Vec::new())
    }
}

#[test]
fn require_ownership_accepts_same_customer_and_forbids_others() {
    let customer = Uuid::new_v4();
    assert!(PortalAuthorizationService::require_ownership(customer, customer, "Order").is_ok());
    let error = PortalAuthorizationService::require_ownership(customer, Uuid::new_v4(), "Order").unwrap_err();
    assert!(matches!(error, PortalError::Forbidden(_)));
}

#[test]
fn validates_password_policy() {
    assert!(PortalAuthorizationService::validate_raw_password("Valid123!").is_ok());
    for bad in [
        "",
        "short1!",
        "alllowercase1!",
        "ALLUPPERCASE1!",
        "NoDigits!!",
        "NoSpecial123",
    ] {
        let error = PortalAuthorizationService::validate_raw_password(bad).unwrap_err();
        assert!(
            matches!(error, PortalError::Validation(_)),
            "expected validation for {bad}"
        );
    }
}

#[tokio::test]
async fn require_product_access_checks_repository() {
    let customer = Uuid::new_v4();
    let product = Uuid::new_v4();
    let allowed = FakeProducts { accessible: true };
    assert!(
        PortalAuthorizationService::require_product_access(&allowed, customer, product)
            .await
            .is_ok()
    );
    let denied = FakeProducts { accessible: false };
    let error = PortalAuthorizationService::require_product_access(&denied, customer, product)
        .await
        .unwrap_err();
    assert!(matches!(error, PortalError::Forbidden(_)));
}
