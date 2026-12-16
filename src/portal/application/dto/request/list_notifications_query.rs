#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct ListNotificationsQuery {
    pub unread: Option<bool>,
}
