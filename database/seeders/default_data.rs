use laravel::db::{self, seeder};

pub const COMPANY_ID: &str = "92000000-0000-0000-0000-000000000001";
pub const SYSTEM_ADMIN_ROLE_ID: &str = "d74ac67a-3929-3101-b622-e5d901ee1d6e";
pub const OPERATOR_ROLE_ID: &str = "19d7455a-2972-3fa1-9e65-bb41a3c313af";
pub const ADMINISTRATION_DEPARTMENT_ID: &str = "039202ac-5005-397d-9d7f-3738bf175d13";
pub const SALES_DEPARTMENT_ID: &str = "8da2543a-f781-3c76-a02d-eb5ee12fe7cd";
pub const ADMIN_USER_ID: &str = "7f1fe22a-69d9-3c6d-862f-213e6bfb631f";
pub const SECOND_ADMIN_USER_ID: &str = "34027983-63d3-3262-8564-6a91f3e56f77";
pub const OPERATOR_USER_ID: &str = "f6b1179f-d9cb-3ec1-b4be-a74baedc14f4";
pub const ADMIN_EMAIL: &str = "gabriel@gmail.com";
pub const SECOND_ADMIN_EMAIL: &str = "admin@gmail.com";
pub const OPERATOR_EMAIL: &str = "operator@parsun.local";

const SQL: &str = r##"

INSERT INTO companies (id, singleton_key, legal_name, trade_name, tax_id, email, phone, website, street, city, region, country, postal_code)
VALUES ('92000000-0000-0000-0000-000000000001', 1, 'Parsun Demo, C.A.', 'Parsun Demo', 'J-00000000-0', 'hello@parsun.local', '+58-212-0000000', 'https://parsun.local', 'Avenida Principal', 'Caracas', 'Distrito Capital', 'Venezuela', '1010')
ON CONFLICT (id) DO NOTHING;

INSERT INTO auth_roles (id, name, description, active, version, system_key) VALUES
('d74ac67a-3929-3101-b622-e5d901ee1d6e', 'System administrator', 'Full installation access', true, 0, 'SYSTEM_ADMIN'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'Operator', 'Daily sales operations', true, 0, 'OPERATOR')
ON CONFLICT (id) DO NOTHING;

INSERT INTO auth_role_permissions (role_id, module, action) VALUES
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'SALES_QUOTES', 'VIEW_LIST'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'SALES_QUOTES', 'VIEW_DETAIL'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'SALES_ORDERS', 'VIEW_LIST'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'SALES_ORDERS', 'VIEW_DETAIL'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'CONTACTS_CUSTOMERS', 'VIEW_LIST'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'CONTACTS_CUSTOMERS', 'VIEW_DETAIL'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_RECEIVABLES', 'VIEW_LIST'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_RECEIVABLES', 'VIEW_DEBT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_RECEIVABLES', 'PAY_ALL'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_RECEIVABLES', 'PARTIAL_PAYMENT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_RECEIVABLES', 'PAY_DIRECT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_RECEIVABLES', 'PAY_WITH_VALIDATION'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'VIEW_LIST'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'VIEW_DEBT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'PAY_ALL'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'PARTIAL_PAYMENT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'PAY_DIRECT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'PAY_WITH_VALIDATION'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'APPROVE_PAYMENT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'REJECT_PAYMENT'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'ADVANCE'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYABLES', 'REFUND'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYMENT_METHODS', 'VIEW_LIST'),
('19d7455a-2972-3fa1-9e65-bb41a3c313af', 'FINANCE_TREASURY_PAYMENT_METHODS', 'VIEW_DETAIL')
ON CONFLICT (role_id, module, action) DO NOTHING;
INSERT INTO auth_departments (id, name, description, active, version) VALUES
('039202ac-5005-397d-9d7f-3738bf175d13', 'Administration', 'Back office', true, 0),
('8da2543a-f781-3c76-a02d-eb5ee12fe7cd', 'Sales', 'Commercial operations', true, 0)
ON CONFLICT (id) DO NOTHING;

INSERT INTO users (id, email, user_name, password_hash, role, active, email_verified,
                   commission_deduction_percentage, created_at, updated_at,
                   first_name, last_name, role_id, department_id)
VALUES
('7f1fe22a-69d9-3c6d-862f-213e6bfb631f', 'gabriel@gmail.com', 'gabriel', '$2a$10$WTOBvAu4GKi0O13UQiL3n.62XjcFaQvBiC0awMpv8t.biw7zBR1J.', 'SUPER_ADMIN', true, true, 1.00, '2026-01-01 08:00:00', '2026-01-01 08:00:00', 'Gabriel', 'Administrator', 'd74ac67a-3929-3101-b622-e5d901ee1d6e', '039202ac-5005-397d-9d7f-3738bf175d13'),
('34027983-63d3-3262-8564-6a91f3e56f77', 'admin@gmail.com', 'admin', '$2a$10$ajqNUk4j9zWhV716ql04xex16et.X0RI93qP1ObIleotPP1wGKztK', 'SUPER_ADMIN', true, true, 1.00, '2026-01-01 08:00:00', '2026-01-01 08:00:00', 'Admin', 'Administrator', 'd74ac67a-3929-3101-b622-e5d901ee1d6e', '039202ac-5005-397d-9d7f-3738bf175d13'),
('f6b1179f-d9cb-3ec1-b4be-a74baedc14f4', 'operator@parsun.local', 'operator', '$2a$10$N9qo8uLOickgx2ZMRZoMyeIjZAgcfl7p92ldGxad68LJZdL17lhWy', 'OPERATOR', true, true, 1.00, '2026-01-01 08:00:00', '2026-01-01 08:00:00', 'Sales', 'Operator', '19d7455a-2972-3fa1-9e65-bb41a3c313af', '8da2543a-f781-3c76-a02d-eb5ee12fe7cd')
ON CONFLICT (id) DO NOTHING;

INSERT INTO categories (id, name, description, active) VALUES
('57072538-18b9-320c-be00-b1baae06de8c', 'Alimentos', 'Categoría de alimentos', true),
('95761824-e3ca-365d-8931-6d47edfd43da', 'Bebidas', 'Categoría de bebidas', true)
ON CONFLICT (id) DO NOTHING;
"##;

#[seeder(without_events)]
pub async fn default_data() -> laravel::Result<()> {
    db::default_connection()?.query(SQL).unprepared().await?;
    Ok(())
}
