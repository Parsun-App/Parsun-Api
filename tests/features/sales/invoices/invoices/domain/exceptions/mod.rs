use app::features::sales::invoices::invoices::domain::exceptions::status_label;

#[test]
fn maps_known_statuses_to_spanish_labels() {
    assert_eq!(status_label("DRAFT"), "Borrador");
    assert_eq!(status_label("PAID"), "Pagada");
    assert_eq!(status_label("PENDING_PAYMENT"), "Pendiente de Pago");
    assert_eq!(status_label("PARTIALLY_PAID"), "Parcialmente Pagada");
    assert_eq!(status_label("FULLY_RETURNED"), "Totalmente Devuelta");
    assert_eq!(status_label("CANCELLED"), "Cancelada");
    assert_eq!(status_label("UNKNOWN"), "");
}
