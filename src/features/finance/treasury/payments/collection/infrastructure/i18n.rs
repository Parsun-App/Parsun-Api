use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Amount exceeds remaining advance balance",
            "finance.treasury.payments.collection.errors.amountExceedsRemainingAdvanceBalance",
        ),
        (
            "Applied amount cannot exceed payment total",
            "finance.treasury.payments.collection.errors.appliedAmountCannotExceedPaymentTotal",
        ),
        (
            "Cannot apply a cancelled advance",
            "finance.treasury.payments.collection.errors.cannotApplyACancelledAdvance",
        ),
        (
            "Cannot apply allocations to a cancelled payment",
            "finance.treasury.payments.collection.errors.cannotApplyAllocationsToACancelledPayment",
        ),
        (
            "Cannot apply to a cancelled payment",
            "finance.treasury.payments.collection.errors.cannotApplyToACancelledPayment",
        ),
        (
            "Cannot cancel an applied payment",
            "finance.treasury.payments.collection.errors.cannotCancelAnAppliedPayment",
        ),
        (
            "Cannot create a refund because the customer has no applied payments",
            "finance.treasury.payments.collection.errors.cannotCreateARefundBecauseTheCustomerHasNoAppliedPayments",
        ),
        (
            "Only cancelled payments can be reactivated",
            "finance.treasury.payments.collection.errors.onlyCancelledPaymentsCanBeReactivated",
        ),
        (
            "Payment is already cancelled",
            "finance.treasury.payments.collection.errors.paymentIsAlreadyCancelled",
        ),
        (
            "Payment method is required when payment amount is greater than zero",
            "finance.treasury.payments.collection.errors.paymentMethodIsRequiredWhenPaymentAmountIsGreaterThanZero",
        ),
        (
            "Refund amount cannot exceed customer's refundable balance",
            "finance.treasury.payments.collection.errors.refundAmountCannotExceedCustomerSRefundableBalance",
        ),
        (
            "Total allocation exceeds remaining payment amount",
            "finance.treasury.payments.collection.errors.totalAllocationExceedsRemainingPaymentAmount",
        ),
        (
            "Allocated amount must be greater than zero",
            "finance.treasury.payments.collection.errors.allocatedAmountMustBeGreaterThanZero",
        ),
        (
            "Approval reason cannot be blank",
            "finance.treasury.payments.collection.errors.approvalReasonCannotBeBlank",
        ),
        (
            "Rejection reason cannot be blank",
            "finance.treasury.payments.collection.errors.rejectionReasonCannotBeBlank",
        ),
        (
            "PaymentNumber cannot be blank",
            "finance.treasury.payments.collection.errors.paymentnumberCannotBeBlank",
        ),
        (
            "Payment amount must be greater than zero",
            "finance.treasury.payments.collection.errors.paymentAmountMustBeGreaterThanZero",
        ),
    ],
    prefixes: &[
        (
            "Only PENDING payments can be approved, current: ",
            "finance.treasury.payments.collection.errors.onlyPendingPaymentsCanBeApproved",
        ),
        (
            "Only PENDING payments can be rejected, current: ",
            "finance.treasury.payments.collection.errors.onlyPendingPaymentsCanBeRejected",
        ),
        (
            "Customer has no unpaid invoices: ",
            "finance.treasury.payments.collection.errors.theCustomerHasNoUnpaidInvoices",
        ),
        (
            "Invoice not found: ",
            "finance.treasury.payments.collection.errors.invoiceNotFound",
        ),
        (
            "Payment not found: ",
            "finance.treasury.payments.collection.errors.paymentNotFound",
        ),
        (
            "Advance not found: ",
            "finance.treasury.payments.collection.errors.advanceNotFound",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
