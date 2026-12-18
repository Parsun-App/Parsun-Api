use laravel::db;
use laravel::http::{Middleware, Next, Request, Response};

use crate::features::platform::auth::token::infrastructure::config::jwt_token_service::decode_access_token;
use crate::shared::infrastructure::i18n::translator::{supported_locale, with_locale};

pub struct SetLocale;

impl Middleware for SetLocale {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let header = request.header("accept-language").map(str::to_owned);
        let mut locale = supported_locale(header.as_deref());
        if let Some(token) = request.bearer_token()
            && let Ok(user) = decode_access_token(token)
        {
            let user_id = user.id;
            if let Ok(Some(preference)) =
                db::query!("SELECT language FROM auth_user_preferences WHERE user_id = {user_id}")
                    .scalar::<String>()
                    .await
                && (preference == "es" || preference == "en")
            {
                locale = preference;
            }
        }
        let response = with_locale(locale.clone(), next.run(request)).await;
        let mut response = response;
        if let Ok(value) = laravel::http::HeaderValue::from_str(&locale) {
            response.headers_mut().insert("content-language", value);
        }
        Ok(response)
    }
}
