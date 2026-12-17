use crate::features::catalog::price_types::application::dto::response::PriceTypeResponse;
use crate::features::catalog::price_types::domain::entity::PriceType;

pub struct PriceTypeMapper;

impl PriceTypeMapper {
    pub fn to_response(price_type: &PriceType, deletable: bool) -> PriceTypeResponse {
        PriceTypeResponse {
            id: price_type.id(),
            name: price_type.name().to_owned(),
            description: price_type.description().map(str::to_owned),
            active: price_type.active(),
            deletable,
            created_at: price_type.created_at().to_owned(),
            updated_at: price_type.updated_at().to_owned(),
        }
    }
}
