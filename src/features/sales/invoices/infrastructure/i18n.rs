use crate::shared::infrastructure::i18n::business::{BusinessMessages, register};

pub static MESSAGES: BusinessMessages = BusinessMessages {
    exact: &[
        (
            "Cannot cancel an invoice that is FULLY_RETURNED",
            "sales.invoices.errors.cannotCancelAnInvoiceThatIsFullyReturned",
        ),
        ("Contrasena incorrecta", "sales.invoices.errors.incorrectPassword"),
        (
            "Debe seleccionar un metodo de pago para el monto restante",
            "sales.invoices.errors.selectAPaymentMethodForTheRemainingAmount",
        ),
        (
            "Due date cannot be before issue date",
            "sales.invoices.errors.dueDateCannotBeBeforeIssueDate",
        ),
        (
            "Invoice is already cancelled",
            "sales.invoices.errors.invoiceIsAlreadyCancelled",
        ),
        (
            "La devolución no pertenece a esta factura",
            "sales.invoices.errors.theReturnDoesNotBelongToThisInvoice",
        ),
        (
            "Only CONFIRMED orders can be invoiced",
            "sales.invoices.errors.onlyConfirmedOrdersCanBeInvoiced",
        ),
        (
            "Only DRAFT invoices can be confirmed",
            "sales.invoices.errors.onlyDraftInvoicesCanBeConfirmed",
        ),
        (
            "Only DRAFT invoices can be deleted",
            "sales.invoices.errors.onlyDraftInvoicesCanBeDeleted",
        ),
        (
            "Only DRAFT invoices can be updated",
            "sales.invoices.errors.onlyDraftInvoicesCanBeUpdated",
        ),
        (
            "Return line does not belong to this invoice",
            "sales.invoices.errors.returnLineDoesNotBelongToThisInvoice",
        ),
        (
            "Se requiere contrasena para confirmar facturas que exceden el limite de credito",
            "sales.invoices.errors.aPasswordIsRequiredToConfirmInvoicesThatExceedTheCreditLimit",
        ),
        (
            "Total does not match sum of line subtotals",
            "sales.returns.errors.totalDoesNotMatchSumOfLineSubtotals",
        ),
        (
            "Amount must be greater than zero",
            "sales.debit_notes.errors.amountMustBeGreaterThanZero",
        ),
        ("Reason cannot be blank", "sales.debit_notes.errors.reasonCannotBeBlank"),
        (
            "DebitNoteNumber cannot be blank",
            "sales.debit_notes.errors.debitnotenumberCannotBeBlank",
        ),
        (
            "Sequence must be greater than zero",
            "sales.debit_notes.errors.sequenceMustBeGreaterThanZero",
        ),
        (
            "Quantity must be greater than zero",
            "sales.returns.errors.quantityMustBeGreaterThanZero",
        ),
        (
            "Unit price must be greater than or equal to zero",
            "sales.returns.errors.unitPriceMustBeGreaterThanOrEqualToZero",
        ),
        (
            "ReturnNumber cannot be blank",
            "sales.returns.errors.returnnumberCannotBeBlank",
        ),
        (
            "CreditNoteNumber cannot be blank",
            "sales.credit_notes.errors.creditnotenumberCannotBeBlank",
        ),
        (
            "Cancellation reason cannot be blank",
            "sales.invoices.errors.cancellationReasonCannotBeBlank",
        ),
        (
            "Quantity cannot be negative",
            "sales.invoices.errors.quantityCannotBeNegative",
        ),
        (
            "Returned quantity cannot be negative",
            "sales.invoices.errors.returnedQuantityCannotBeNegative",
        ),
        (
            "InvoiceNumber cannot be blank",
            "sales.invoices.errors.invoicenumberCannotBeBlank",
        ),
        (
            "Return total cannot be negative",
            "sales.invoices.errors.returnTotalCannotBeNegative",
        ),
        (
            "Return quantity must be positive",
            "sales.invoices.errors.returnQuantityMustBePositive",
        ),
        (
            "Invoice must have at least one line",
            "sales.invoices.errors.invoiceMustHaveAtLeastOneLine",
        ),
        (
            "Return must have at least one line",
            "sales.returns.errors.returnMustHaveAtLeastOneLine",
        ),
        (
            "Return must contain at least one line",
            "sales.invoices.errors.returnMustContainAtLeastOneLine",
        ),
        (
            "Cannot cancel an invoice with active payments or notes",
            "sales.invoices.errors.cannotCancelAnInvoiceWithActivePaymentsOrNotes",
        ),
        (
            "Cancellation reason is required",
            "sales.invoices.errors.cancellationReasonIsRequired",
        ),
        ("Amount is required", "sales.credit_notes.errors.amountIsRequired"),
        ("Reason is required", "sales.credit_notes.errors.reasonIsRequired"),
        (
            "Reason must be at most 500 characters",
            "sales.credit_notes.errors.reasonMustBeAtMost500Characters",
        ),
        (
            "Invoice has no remaining amount available for a credit note",
            "sales.credit_notes.errors.invoiceHasNoRemainingAmount",
        ),
        (
            "Return type is required",
            "sales.returns.errors.returnTypeIsRequired",
        ),
        (
            "Invoice does not accept returns in its current state",
            "sales.returns.errors.invoiceDoesNotAcceptReturns",
        ),
        (
            "At least one return line is required",
            "sales.returns.errors.atLeastOneReturnLineIsRequired",
        ),
        ("Invoice line is required", "sales.returns.errors.invoiceLineIsRequired"),
        ("Product is required", "sales.returns.errors.productIsRequired"),
        ("Quantity is required", "sales.returns.errors.quantityIsRequired"),
        ("Unit price is required", "sales.returns.errors.unitPriceIsRequired"),
        ("Subtotal is required", "sales.returns.errors.subtotalIsRequired"),
        (
            "Unit price and subtotal must be greater than or equal to zero",
            "sales.returns.errors.unitPriceAndSubtotalMustBeGreaterThanOrEqualToZero",
        ),
        (
            "Return line product does not match the invoice line",
            "sales.returns.errors.returnLineProductDoesNotMatchTheInvoiceLine",
        ),
        (
            "Return line unit price does not match the invoice line",
            "sales.returns.errors.returnLineUnitPriceDoesNotMatchTheInvoiceLine",
        ),
        (
            "Return line subtotal does not match quantity and unit price",
            "sales.returns.errors.returnLineSubtotalDoesNotMatchQuantityAndUnitPrice",
        ),
        (
            "At least one allocation is required",
            "sales.returns.errors.atLeastOneAllocationIsRequired",
        ),
        (
            "Allocation warehouse is required",
            "sales.returns.errors.allocationWarehouseIsRequired",
        ),
        (
            "Allocated quantity must be greater than zero",
            "sales.returns.errors.allocatedQuantityMustBeGreaterThanZero",
        ),
        (
            "Allocations must add up to the returned quantity",
            "sales.returns.errors.allocationsMustAddUpToTheReturnedQuantity",
        ),
        (
            "Invoice has no remaining amount available for a return",
            "sales.returns.errors.invoiceHasNoRemainingAmountForAReturn",
        ),
    ],
    prefixes: &[
        (
            "Cannot delete debit note for invoice ",
            "sales.debit_notes.errors.cannotDeleteADebitNoteForThisInvoiceInItsCurrentState",
        ),
        (
            "Cannot delete credit note for invoice ",
            "sales.credit_notes.errors.cannotDeleteACreditNoteForThisInvoiceInItsCurrentState",
        ),
        (
            "Cannot create debit note for invoice ",
            "sales.debit_notes.errors.cannotCreateADebitNoteForThisInvoiceInItsCurrentState",
        ),
        (
            "Cannot create credit note for invoice ",
            "sales.credit_notes.errors.cannotCreateACreditNoteForThisInvoiceInItsCurrentState",
        ),
        ("Invalid return type: ", "sales.returns.errors.invalidReturnType"),
        ("Warehouse not found: ", "sales.returns.errors.warehouseNotFound"),
        (
            "Order does not belong to the invoice customer: ",
            "sales.invoices.errors.theOrderDoesNotBelongToTheInvoiceCustomer",
        ),
        (
            "Quote does not belong to the invoice customer: ",
            "sales.invoices.errors.theQuoteDoesNotBelongToTheInvoiceCustomer",
        ),
        (
            "Only draft or confirmed orders can be linked to an invoice: ",
            "sales.invoices.errors.onlyDraftOrConfirmedOrdersCanBeLinkedToAnInvoice",
        ),
        (
            "Only draft quotes can be linked to an invoice: ",
            "sales.invoices.errors.onlyDraftQuotesCanBeLinkedToAnInvoice",
        ),
        (
            "Invalid payment type: ",
            "sales.invoices.errors.thePaymentTypeMustBeCashOrCredit",
        ),
        ("Debit note not found: ", "sales.debit_notes.errors.debitNoteNotFound"),
        (
            "Credit note not found: ",
            "sales.credit_notes.errors.creditNoteNotFound",
        ),
        ("Return not found with id: ", "sales.returns.errors.returnNotFound"),
        ("Invoice not found with id: ", "sales.invoices.errors.invoiceNotFound"),
        ("Customer not found: ", "sales.invoices.errors.customerNotFound"),
        ("Product not found: ", "sales.invoices.errors.productNotFound"),
        ("Quote not found: ", "sales.invoices.errors.quoteNotFound"),
        ("User not found: ", "sales.invoices.errors.userNotFound"),
        (
            "Unsupported invoice action: ",
            "sales.invoices.errors.theRequestedInvoiceActionIsNotSupported",
        ),
    ],
};

pub fn register_messages() {
    register(&MESSAGES);
}
