use crate::features::platform::auth::user::application::dto::response::user_response::UserResponse;
use crate::features::platform::auth::user::domain::entity::user::User;

pub fn to_response(user: &User, deletable: bool, language: String) -> UserResponse {
    UserResponse {
        id: user.id,
        email: user.email.clone(),
        user_name: user.user_name.clone(),
        role: user.role.clone(),
        active: user.active,
        email_verified: user.email_verified,
        deletable,
        first_name: Some(user.first_name.clone()),
        last_name: Some(user.last_name.clone()),
        address: user.address.clone(),
        phone: user.phone.clone(),
        role_id: user.role_id,
        department_id: user.department_id,
        role_name: user.role_name.clone(),
        department_name: user.department_name.clone(),
        created_at: user.created_at.clone(),
        updated_at: user.updated_at.clone(),
        photo_path: user.photo_path.clone(),
        language,
    }
}
