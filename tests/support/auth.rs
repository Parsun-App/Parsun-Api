use app::seeders::default_data::{
    ADMIN_EMAIL, ADMIN_USER_ID, OPERATOR_EMAIL, OPERATOR_USER_ID, SECOND_ADMIN_EMAIL, SECOND_ADMIN_USER_ID,
};
use app::shared::infrastructure::security::issue_access_token;
use uuid::Uuid;

pub fn parse_id(raw: &str) -> Uuid {
    Uuid::parse_str(raw).expect("seeded id must be a valid uuid")
}

pub fn admin_id() -> Uuid {
    parse_id(ADMIN_USER_ID)
}

pub fn second_admin_id() -> Uuid {
    parse_id(SECOND_ADMIN_USER_ID)
}

pub fn operator_id() -> Uuid {
    parse_id(OPERATOR_USER_ID)
}

pub fn token_for(id: Uuid, email: &str, role: &str) -> String {
    issue_access_token(id, email, role).expect("access token").0
}

pub fn admin_token() -> String {
    token_for(admin_id(), ADMIN_EMAIL, "SUPER_ADMIN")
}

pub fn second_admin_token() -> String {
    token_for(second_admin_id(), SECOND_ADMIN_EMAIL, "SUPER_ADMIN")
}

pub fn operator_token() -> String {
    token_for(operator_id(), OPERATOR_EMAIL, "OPERATOR")
}
