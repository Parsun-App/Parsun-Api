use laravel::db;
use laravel::http::UploadedFile;
use laravel::numeric::Decimal;
use uuid::Uuid;

use crate::features::finance::treasury::payments::collection::infrastructure::persistence::adapters::payment_repository_adapter::PaymentRepositoryAdapter;
use crate::features::finance::treasury::shared::error::{FinanceError, FinanceResult};
use crate::features::finance::treasury::shared::payment_voucher::{store_voucher_file, validate_voucher};
use crate::features::portal::application::dto::request::PaymentSplitRequest;

#[derive(Debug, Clone)]
pub struct ResolvedPaymentSplit {
    pub payment_method_id: Option<Uuid>,
    pub source: String,
    pub amount: Decimal,
    pub reference_number: Option<String>,
    pub voucher_path: Option<String>,
}

#[derive(Debug, Default)]
pub struct SplitResolution {
    pub splits: Vec<ResolvedPaymentSplit>,
    pub balance_amount: Decimal,
    pub payment_method_id: Option<Uuid>,
    pub reference_number: Option<String>,
    pub voucher_path: Option<String>,
}

pub fn zero() -> Decimal {
    Decimal::from(0)
}

fn normalize_reference(reference: Option<String>) -> Option<String> {
    reference
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

pub async fn resolve_finance_payment_splits(
    customer_id: Uuid,
    total: Decimal,
    request_splits: Option<Vec<PaymentSplitRequest>>,
    legacy_method_id: Option<Uuid>,
    legacy_reference: Option<String>,
    legacy_voucher_path: Option<String>,
    legacy_justificante: &Option<UploadedFile>,
    split_justificantes: &Option<Vec<UploadedFile>>,
) -> FinanceResult<SplitResolution> {
    let stored_split_files = match split_justificantes {
        Some(files) => {
            let mut stored = Vec::new();
            for file in files {
                stored.push(store_voucher_file(file).await?);
            }
            stored
        }
        None => Vec::new(),
    };
    let legacy_voucher = if let Some(file) = legacy_justificante {
        Some(store_voucher_file(file).await?)
    } else {
        legacy_voucher_path.filter(|value| !value.trim().is_empty())
    };

    let Some(request_splits) = request_splits.filter(|items| !items.is_empty()) else {
        return Ok(SplitResolution {
            splits: Vec::new(),
            balance_amount: zero(),
            payment_method_id: legacy_method_id,
            reference_number: legacy_reference,
            voucher_path: legacy_voucher,
        });
    };

    let mut splits = Vec::with_capacity(request_splits.len());
    let mut splits_total = zero();
    let mut balance_total = zero();
    for split in request_splits {
        let amount = split
            .amount
            .ok_or_else(|| FinanceError::Validation("Cada forma de pago debe indicar un monto".into()))?;
        if amount <= zero() {
            return Err(FinanceError::Validation(
                "El monto de cada forma de pago debe ser mayor a cero".into(),
            ));
        }
        splits_total = splits_total + amount.clone();
        let reference = normalize_reference(split.reference_number);
        if let Some(method_id) = split.payment_method_id {
            let active: Option<i64> = db::query!(
                "SELECT COUNT(*) FROM payment_methods WHERE id = {method_id} AND is_active = true"
            )
            .scalar::<i64>()
            .await?;
            if active.unwrap_or(0) == 0 {
                return Err(FinanceError::Validation(
                    "Método de pago no válido o inactivo".into(),
                ));
            }
            let uploaded_voucher = match split.voucher_index {
                Some(index) if index >= 0 => Some(
                    stored_split_files
                        .get(index as usize)
                        .cloned()
                        .ok_or_else(|| FinanceError::Validation("Comprobante de pago no encontrado".into()))?,
                ),
                Some(_) => {
                    return Err(FinanceError::Validation(
                        "Comprobante de pago no válido".into(),
                    ))
                }
                None => None,
            };
            let voucher_path = uploaded_voucher.or_else(|| {
                if stored_split_files.is_empty() {
                    legacy_voucher.clone()
                } else {
                    None
                }
            });
            if reference.is_none() && voucher_path.is_none() {
                return Err(FinanceError::Validation(
                    "Cada forma de pago debe tener su referencia o comprobante adjunto".into(),
                ));
            }
            splits.push(ResolvedPaymentSplit {
                payment_method_id: Some(method_id),
                source: "PAYMENT_METHOD".into(),
                amount,
                reference_number: reference,
                voucher_path,
            });
        } else {
            balance_total = balance_total + amount.clone();
            splits.push(ResolvedPaymentSplit {
                payment_method_id: None,
                source: "CUSTOMER_BALANCE".into(),
                amount,
                reference_number: reference,
                voucher_path: None,
            });
        }
    }
    if splits_total != total {
        return Err(FinanceError::Validation(
            "La suma de las formas de pago debe ser igual al monto total".into(),
        ));
    }
    if balance_total > zero() {
        let repository = PaymentRepositoryAdapter::new();
        let available = repository
            .customer_balance(customer_id)
            .await?
            .unwrap_or_else(zero);
        if balance_total > available {
            return Err(FinanceError::Validation("Saldo a favor insuficiente".into()));
        }
    }
    let payment_method_id = splits.iter().find_map(|split| split.payment_method_id);
    let reference_number = splits.iter().find_map(|split| split.reference_number.clone());
    let voucher_path = splits.iter().find_map(|split| split.voucher_path.clone());
    let balance_amount = balance_total;
    Ok(SplitResolution {
        splits,
        balance_amount,
        payment_method_id,
        reference_number,
        voucher_path,
    })
}

pub async fn persist_payment_splits(payment_id: Uuid, resolution: &SplitResolution) -> FinanceResult<()> {
    let splits: Vec<ResolvedPaymentSplit> = if resolution.splits.is_empty() {
        let mut fallback = Vec::new();
        if resolution.balance_amount > zero() {
            fallback.push(ResolvedPaymentSplit {
                payment_method_id: None,
                source: "CUSTOMER_BALANCE".into(),
                amount: resolution.balance_amount.clone(),
                reference_number: None,
                voucher_path: None,
            });
        }
        fallback
    } else {
        resolution.splits.clone()
    };
    for (position, split) in splits.into_iter().enumerate() {
        let id = Uuid::new_v4();
        let position = position as i32;
        let payment_method_id = split.payment_method_id;
        let source = &split.source;
        let amount = &split.amount;
        let reference_number = split.reference_number.as_deref();
        let voucher_path = split.voucher_path.as_deref();
        db::query!(
            "INSERT INTO payment_splits (id, payment_id, payment_method_id, source, amount,
                position, reference_number, voucher_path, created_at)
             VALUES ({id}, {payment_id}, {payment_method_id}, {source}, {amount},
                {position}, {reference_number}, {voucher_path}, CURRENT_TIMESTAMP)"
        )
        .insert()
        .await?;
    }
    Ok(())
}

#[allow(dead_code)]
fn _validate(file: &UploadedFile) -> FinanceResult<()> {
    validate_voucher(file)
}
