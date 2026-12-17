use laravel::auth::Authenticated;
use laravel::http::{Json, NoContent};
use laravel::prelude::*;

use crate::features::portal::application::dto::request::ListNotificationsQuery;
use crate::features::portal::application::dto::response::{NotificationResponse, UnreadCountResponse};
use crate::features::portal::application::operations::use_case::{
    ListPortalNotificationsUseCase, MarkAllNotificationsReadUseCase,
    MarkNotificationReadUseCase, UnreadNotificationsCountUseCase,
};
use crate::features::portal::infrastructure::web::{customer_id, parse_id, repository, to_http};
use crate::shared::infrastructure::security::JwtUser;

pub async fn list(
    Authenticated(user): Authenticated<JwtUser>,
    Query(query): Query<ListNotificationsQuery>,
) -> laravel::Result<Json<Vec<NotificationResponse>>> {
    let id = customer_id(&user)?;
    let use_case = ListPortalNotificationsUseCase::new(repository());
    let response = use_case.execute(id, query.unread).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn unread_count(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<Json<UnreadCountResponse>> {
    let id = customer_id(&user)?;
    let use_case = UnreadNotificationsCountUseCase::new(repository());
    let count = use_case.execute(id).await.map_err(to_http)?;
    Ok(Json(UnreadCountResponse { count }))
}

pub async fn mark_as_read(
    Authenticated(user): Authenticated<JwtUser>,
    Params(id): Params<String>,
) -> laravel::Result<Json<NotificationResponse>> {
    let customer = customer_id(&user)?;
    let notification_id = parse_id(id)?;
    let use_case = MarkNotificationReadUseCase::new(repository());
    let response = use_case.execute(customer, notification_id).await.map_err(to_http)?;
    Ok(Json(response))
}

pub async fn mark_all_as_read(
    Authenticated(user): Authenticated<JwtUser>,
) -> laravel::Result<NoContent> {
    let id = customer_id(&user)?;
    let use_case = MarkAllNotificationsReadUseCase::new(repository());
    use_case.execute(id).await.map_err(to_http)?;
    Ok(NoContent)
}
