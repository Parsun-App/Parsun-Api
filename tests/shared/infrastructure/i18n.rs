use app::shared::infrastructure::i18n::{
    current_locale, supported_locale, text, text_for, translate_message, with_locale,
};
use laravel::testing::prelude::*;

use crate::support::auth::{admin_id, admin_token};

#[test]
fn supported_locale_respects_quality_weights_and_falls_back_to_spanish() {
    assert_eq!(supported_locale(Some("fr-FR,de;q=0.7")), "es");
    assert_eq!(supported_locale(Some("es;q=0.5,en-US;q=0.9")), "en");
    assert_eq!(supported_locale(Some("en;q=0,es;q=0.8")), "es");
    assert_eq!(supported_locale(Some("fr,en-GB;q=0.8")), "en");
    assert_eq!(supported_locale(None), "es");
    assert_eq!(supported_locale(Some("   ")), "es");
}

#[test]
fn supports_spanish_and_english_message_keys() {
    assert_eq!(
        text_for("es", "errors.forbidden"),
        "No tienes permiso para realizar esta operación"
    );
    assert_eq!(text_for("en", "errors.forbidden"), "Forbidden");
    assert_eq!(text_for("en", "missing.key"), "missing.key");
    assert_eq!(
        text("errors.forbidden"),
        "No tienes permiso para realizar esta operación"
    );
}

#[laravel::test]
async fn translate_business_and_detail_messages_with_parameters(_app: Application) {
    with_locale("es".to_owned(), async {
        assert_eq!(
            translate_message("Only DRAFT invoices can be confirmed"),
            "Solo se pueden confirmar facturas en borrador"
        );
        assert_eq!(
            translate_message("Insufficient stock: available=7, requested=12"),
            "Stock insuficiente: disponible 7, solicitado 12"
        );
        assert_eq!(
            translate_message("La cantidad devuelta (12) excede la cantidad original (7)"),
            "La cantidad devuelta (12) supera la cantidad original (7)"
        );
        assert_eq!(
            translate_message("Credit note amount cannot exceed the invoice total (267.06)"),
            "El monto de la nota de crédito no puede superar el total de la factura (267.06)"
        );
        assert_eq!(
            translate_message("Return line product does not match the invoice line"),
            "El producto de la devolución no coincide con la línea de la factura"
        );
        assert_eq!(
            translate_message("Cannot cancel an invoice with active payments or notes"),
            "No se puede cancelar una factura con pagos activos o notas"
        );
        assert_eq!(
            translate_message("Unsupported language"),
            "El idioma debe ser español (es) o inglés (en)"
        );
        assert_eq!(
            translate_message("Upload a PNG or JPEG image"),
            "Sube una imagen PNG o JPEG"
        );
        assert_eq!(current_locale(), "es");
    })
    .await;

    with_locale("en".to_owned(), async {
        assert_eq!(
            translate_message("Only DRAFT invoices can be confirmed"),
            "Only DRAFT invoices can be confirmed"
        );
        assert_eq!(
            translate_message("Insufficient stock: available=7, requested=12"),
            "Insufficient stock: available 7, requested 12"
        );
        assert_eq!(
            translate_message("La cantidad devuelta (12) excede la cantidad original (7)"),
            "Returned quantity (12) exceeds the original quantity (7)"
        );
        assert_eq!(
            translate_message("Credit note amount cannot exceed the invoice total (267.06)"),
            "Credit note amount cannot exceed the invoice total (267.06)"
        );
        assert_eq!(
            translate_message("Return line product does not match the invoice line"),
            "Return line product does not match the invoice line"
        );
        assert_eq!(
            translate_message("Cannot cancel an invoice with active payments or notes"),
            "Cannot cancel an invoice with active payments or notes"
        );
        assert_eq!(
            translate_message("User name cannot exceed 100 characters"),
            "The user name cannot exceed 100 characters"
        );
        assert_eq!(
            translate_message("User name cannot exceed 100 characters"),
            "The user name cannot exceed 100 characters"
        );
    })
    .await;
    assert_eq!(current_locale(), "es");
}

#[laravel::test]
async fn business_errors_use_request_language_and_content_language_header(app: Application) {
    app.post("/api/auth/login")
        .json(json!({ "email": "gabriel@gmail.com", "password": "wrong" }))
        .await
        .assert_unauthorized()
        .assert_header("content-language", "es")
        .assert_json_path("message", "El correo electrónico o la contraseña no son correctos");

    app.post("/api/auth/login")
        .header("Accept-Language", "en-US,en;q=0.9")
        .json(json!({ "email": "gabriel@gmail.com", "password": "wrong" }))
        .await
        .assert_unauthorized()
        .assert_header("content-language", "en")
        .assert_json_path("message", "Invalid email or password");

    app.post("/api/auth/login")
        .header("Accept-Language", "fr,en-GB;q=0.8")
        .json(json!({ "email": "gabriel@gmail.com", "password": "wrong" }))
        .await
        .assert_unauthorized()
        .assert_header("content-language", "en");
}

#[laravel::test]
async fn authenticated_preference_overrides_accept_language_header(app: Application) {
    let user_id = admin_id();
    laravel::db::query!(
        "INSERT INTO auth_user_preferences (user_id, language) VALUES ({user_id}, 'en')
         ON CONFLICT (user_id) DO UPDATE SET language = 'en'"
    )
    .update()
    .await
    .expect("preference");
    let missing = uuid::Uuid::new_v4();

    app.get(&format!("/api/invoices/{missing}"))
        .token(admin_token())
        .header("Accept-Language", "es")
        .await
        .assert_not_found()
        .assert_header("content-language", "en");
}

#[laravel::test]
async fn validation_errors_are_translated(app: Application) {
    let response = app
        .post("/api/auth/login")
        .header("Accept-Language", "en")
        .json(json!({ "email": 42, "password": "Secret" }))
        .await;
    response
        .assert_header("content-language", "en")
        .assert_status(422)
        .assert_json_path("message", "Field email is invalid");
    assert!(response.json()["errors"]["email"][0].is_string());

    app.post("/api/auth/login")
        .json(json!({ "email": 42, "password": "Secret" }))
        .await
        .assert_status(422)
        .assert_header("content-language", "es")
        .assert_json_path("message", "El campo correo electrónico no es válido");
}

#[laravel::test]
async fn notifications_translate_with_locale_and_arguments(app: Application) {
    let id = uuid::Uuid::new_v4();
    let user_id = admin_id();
    let reference_id = uuid::Uuid::new_v4();
    laravel::db::query!(
        "INSERT INTO notifications
            (id, user_id, type, title, message, title_key, message_key,
             message_arguments, reference_type, reference_id, is_read, created_at)
         VALUES
            ({id}, {user_id}, 'PAYMENT_PENDING_APPROVAL', 'Pago pendiente de verificación',
             'fallback', 'notifications.payment_pending_approval.title',
             'notifications.payment_pending_approval.message',
             '[\"i18n:platform.auth.domains.sales_invoices_invoices\", \"$125,00\"]'::jsonb,
             'PAYMENT', {reference_id}, false, CURRENT_TIMESTAMP)"
    )
    .insert()
    .await
    .expect("notification");

    app.get("/api/notifications")
        .token(admin_token())
        .await
        .assert_ok()
        .assert_json_path("0.title", "Pago pendiente de verificación")
        .assert_json_path("0.message", "Facturas registró un pago por $125,00");

    app.get("/api/notifications")
        .token(admin_token())
        .header("Accept-Language", "en")
        .await
        .assert_ok()
        .assert_json_path("0.title", "Payment pending verification")
        .assert_json_path("0.message", "Invoices registered a payment of $125,00");
}

#[test]
fn translates_cancelled_portal_notifications_in_spanish_and_english() {
    use app::shared::infrastructure::i18n::notification::translate_notification_for;

    let args = vec![
        "Cliente Demo".to_owned(),
        "ORD-2026-00001".to_owned(),
        "Ya no lo necesita".to_owned(),
    ];

    let (es_title, es_message) = translate_notification_for(
        "es",
        "Pedido cancelado",
        "fallback",
        Some("notifications.order_cancelled.title"),
        Some("notifications.order_cancelled.message"),
        &args,
    );
    assert_eq!(es_title, "Pedido cancelado");
    assert_eq!(
        es_message,
        "Cliente Demo canceló el pedido ORD-2026-00001. Motivo: Ya no lo necesita"
    );

    let (en_title, en_message) = translate_notification_for(
        "en",
        "Pedido cancelado",
        "fallback",
        Some("notifications.order_cancelled.title"),
        Some("notifications.order_cancelled.message"),
        &args,
    );
    assert_eq!(en_title, "Order cancelled");
    assert_eq!(
        en_message,
        "Cliente Demo cancelled order ORD-2026-00001. Reason: Ya no lo necesita"
    );

    let quote_args = vec![
        "Cliente Demo".to_owned(),
        "PRE-2026-0001".to_owned(),
        "Vencido".to_owned(),
    ];
    let (quote_title, quote_message) = translate_notification_for(
        "en",
        "Presupuesto cancelado",
        "fallback",
        Some("notifications.quote_cancelled.title"),
        Some("notifications.quote_cancelled.message"),
        &quote_args,
    );
    assert_eq!(quote_title, "Quote cancelled");
    assert_eq!(
        quote_message,
        "Cliente Demo cancelled quote PRE-2026-0001. Reason: Vencido"
    );
}
