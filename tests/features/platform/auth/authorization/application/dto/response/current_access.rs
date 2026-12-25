use app::features::platform::auth::authorization::application::dto::response::CurrentAccess;
use uuid::Uuid;

#[test]
fn serializes_current_access_in_camel_case() {
    let access = CurrentAccess {
        role_id: Uuid::parse_str("19d7455a-2972-3fa1-9e65-bb41a3c313af").expect("uuid"),
        role_name: "Operator".into(),
        department_id: Some(Uuid::parse_str("8da2543a-f781-3c76-a02d-eb5ee12fe7cd").expect("uuid")),
        system_administrator: false,
        permissions: vec!["USERS_VIEW_LIST".into()],
    };

    let value = serde_json::to_value(&access).expect("serialize");

    assert_eq!(value["roleId"], "19d7455a-2972-3fa1-9e65-bb41a3c313af");
    assert_eq!(value["roleName"], "Operator");
    assert_eq!(value["departmentId"], "8da2543a-f781-3c76-a02d-eb5ee12fe7cd");
    assert_eq!(value["systemAdministrator"], false);
    assert_eq!(value["permissions"][0], "USERS_VIEW_LIST");
}
