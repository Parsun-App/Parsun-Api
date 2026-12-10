CREATE INDEX idx_invoices_status_issue_date ON invoices (status, issue_date);
CREATE INDEX idx_invoices_issue_date ON invoices (issue_date);
CREATE INDEX idx_invoices_customer_status_issue_date ON invoices (customer_id, status, issue_date);
CREATE INDEX idx_invoice_lines_product_invoice ON invoice_lines (product_id, invoice_id);
