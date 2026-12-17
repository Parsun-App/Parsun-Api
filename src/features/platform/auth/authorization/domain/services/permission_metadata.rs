use serde::Serialize;

use super::permission_registry::{actions_for, module_actions};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionEntry {
    pub code: String,
    pub label_key: String,
    pub description_key: String,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DomainCatalog {
    pub module: String,
    pub label_key: String,
    pub sort_order: i32,
    pub permissions: Vec<PermissionEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmoduleCatalog {
    pub submodule: Option<String>,
    pub label_key: String,
    pub sort_order: i32,
    pub domains: Vec<DomainCatalog>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AreaCatalog {
    pub area: String,
    pub label_key: String,
    pub sort_order: i32,
    pub submodules: Vec<SubmoduleCatalog>,
}

struct AreaDef {
    area: &'static str,
    key: &'static str,
    order: i32,
    submodules: Vec<SubmoduleDef>,
}

struct SubmoduleDef {
    submodule: Option<&'static str>,
    key: &'static str,
    order: i32,
    domains: Vec<DomainDef>,
}

struct DomainDef {
    module: &'static str,
    order: i32,
}

fn domain(module: &'static str, order: i32) -> DomainDef {
    DomainDef { module, order }
}

fn submodule(submodule: Option<&'static str>, key: &'static str, order: i32, domains: Vec<DomainDef>) -> SubmoduleDef {
    SubmoduleDef { submodule, key, order, domains }
}

fn area(area: &'static str, key: &'static str, order: i32, submodules: Vec<SubmoduleDef>) -> AreaDef {
    AreaDef { area, key, order, submodules }
}

pub fn module_key(module: &str) -> String {
    match module {
        "CONTACTS_CUSTOMERS" => "customers".to_owned(),
        "CONTACTS_SUPPLIERS" => "suppliers".to_owned(),
        _ => module.to_ascii_lowercase(),
    }
}

pub fn domain_label_key(module: &str) -> String {
    format!("platform.auth.domains.{}", module_key(module))
}

fn action_order(action: &str) -> i32 {
    match action {
        "VIEW_LIST" | "VIEW" => 10,
        "VIEW_DETAIL" => 20,
        "EDIT" => 30,
        "DELETE" => 40,
        "CREATE" => 50,
        "TOGGLE_ACTIVE" => 55,
        "REPORT_PDF" => 60,
        "DOWNLOAD_PDF" => 70,
        "COMMERCIAL_CATALOG_PDF" => 80,
        "CONVERT_TO_ORDER" => 90,
        "CONVERT_TO_INVOICE" => 100,
        "CONFIRM" => 110,
        "CANCEL" => 120,
        "DUPLICATE" => 130,
        "VIEW_STOCK" => 140,
        "MOVEMENT_HISTORY" => 150,
        "RECORD_ENTRY" => 160,
        "RECORD_EXIT" => 170,
        "REPORT_STOCK" => 180,
        "REPORT_MOVEMENTS" => 190,
        "OPEN" => 220,
        "CLOSE" => 230,
        "VIEW_DEBT" => 240,
        "PAY_ALL" => 250,
        "PARTIAL_PAYMENT" => 260,
        "PAY_DIRECT" => 270,
        "PAY_WITH_VALIDATION" => 280,
        "REFUND" => 290,
        "ADVANCE" => 300,
        "APPROVE_PAYMENT" => 310,
        "REJECT_PAYMENT" => 320,
        "VIEW_BALANCE" => 330,
        "BALANCE" => 340,
        _ => 999,
    }
}

fn build_domain(def: DomainDef) -> DomainCatalog {
    let key = module_key(def.module);
    let actions: &[&str] = actions_for(def.module).unwrap_or(&[]);
    let mut permissions: Vec<PermissionEntry> = actions
        .iter()
        .map(|action| {
            let label_key = format!(
                "platform.auth.permissions.{}.{}",
                key,
                action.to_ascii_lowercase()
            );
            PermissionEntry {
                code: format!("{}_{}", def.module, action),
                description_key: format!("{label_key}.description"),
                label_key,
                sort_order: action_order(action),
            }
        })
        .collect();
    permissions.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then_with(|| a.code.cmp(&b.code)));
    DomainCatalog {
        label_key: domain_label_key(def.module),
        module: def.module.to_owned(),
        sort_order: def.order,
        permissions,
    }
}

pub fn catalog_areas() -> Vec<AreaCatalog> {
    let defs = vec![
        area("SALES", "sales", 10, vec![
            submodule(None, "sales", 10, vec![
                domain("SALES_QUOTES", 10),
                domain("SALES_ORDERS", 20),
            ]),
            submodule(Some("INVOICES"), "invoices", 20, vec![
                domain("SALES_INVOICES_INVOICES", 10),
                domain("SALES_INVOICES_RETURNS", 20),
                domain("SALES_INVOICES_CREDIT_NOTES", 30),
                domain("SALES_INVOICES_DEBIT_NOTES", 40),
            ]),
        ]),
        area("PURCHASES", "purchases", 20, vec![
            submodule(None, "purchases", 10, vec![domain("PURCHASES", 10)]),
        ]),
        area("CATALOG", "catalog", 30, vec![
            submodule(None, "catalog", 10, vec![
                domain("CATALOG_PRODUCTS", 10),
                domain("CATALOG_CATEGORIES", 20),
                domain("CATALOG_PRICES", 30),
            ]),
        ]),
        area("INVENTORY", "inventory", 40, vec![
            submodule(None, "inventory", 10, vec![domain("INVENTORY_WAREHOUSES", 10)]),
        ]),
        area("FINANCE", "finance", 50, vec![
            submodule(Some("FINANCE_TREASURY"), "finance_treasury", 10, vec![
                domain("FINANCE_TREASURY_RECEIVABLES", 20),
                domain("FINANCE_TREASURY_PAYABLES", 25),
                domain("FINANCE_TREASURY_PAYMENT_METHODS", 30),
            ]),
        ]),
        area("CONTACTS", "contacts", 60, vec![
            submodule(None, "contacts", 10, vec![
                domain("CONTACTS_CUSTOMERS", 10),
                domain("CONTACTS_SUPPLIERS", 20),
            ]),
        ]),
        area("ANALYTICS", "analytics", 70, vec![
            submodule(None, "analytics", 10, vec![domain("DASHBOARD", 10)]),
        ]),
        area("PORTAL", "portal", 80, vec![
            submodule(None, "portal", 10, vec![
                domain("PORTAL_DASHBOARD", 10),
                domain("PORTAL_PRODUCTS", 20),
                domain("PORTAL_QUOTES", 30),
                domain("PORTAL_ORDERS", 40),
                domain("PORTAL_INVOICES", 50),
                domain("PORTAL_PAYMENTS", 60),
                domain("PORTAL_PROFILE", 70),
            ]),
        ]),
        area("PLATFORM", "platform", 90, vec![
            submodule(None, "platform", 10, vec![
                domain("USERS", 10),
                domain("ROLES", 20),
                domain("DEPARTMENTS", 30),
                domain("COMPANY", 40),
                domain("AUDIT_TRAIL", 50),
                domain("SYSTEM", 60),
            ]),
        ]),
    ];

    let mut areas: Vec<AreaCatalog> = defs
        .into_iter()
        .map(|area_def| {
            let mut submodules: Vec<SubmoduleCatalog> = area_def
                .submodules
                .into_iter()
                .map(|sub_def| {
                    let mut domains: Vec<DomainCatalog> = sub_def
                        .domains
                        .into_iter()
                        .map(build_domain)
                        .collect();
                    domains.sort_by(|a, b| {
                        a.sort_order
                            .cmp(&b.sort_order)
                            .then_with(|| a.module.cmp(&b.module))
                    });
                    SubmoduleCatalog {
                        submodule: sub_def.submodule.map(str::to_owned),
                        label_key: format!("platform.auth.submodules.{}", sub_def.key),
                        sort_order: sub_def.order,
                        domains,
                    }
                })
                .collect();
            submodules.sort_by(|a, b| {
                a.sort_order.cmp(&b.sort_order).then_with(|| {
                    a.submodule
                        .clone()
                        .unwrap_or_default()
                        .cmp(&b.submodule.clone().unwrap_or_default())
                })
            });
            AreaCatalog {
                area: area_def.area.to_owned(),
                label_key: format!("platform.auth.areas.{}", area_def.key),
                sort_order: area_def.order,
                submodules,
            }
        })
        .collect();
    areas.sort_by(|a, b| a.sort_order.cmp(&b.sort_order).then_with(|| a.area.cmp(&b.area)));
    areas
}

pub fn notification_eligible_modules() -> Vec<String> {
    let mut result = Vec::new();
    for (module, actions) in module_actions() {
        if actions
            .iter()
            .any(|action| crate::features::platform::notifications::application::activity::services::activity_action_policy::is_mutating(action))
        {
            result.push((*module).to_owned());
        }
    }
    result.sort();
    result
}
