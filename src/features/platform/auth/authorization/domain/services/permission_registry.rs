use std::collections::{HashMap, HashSet};

pub const MODULES: &[(&str, &[&str])] = &[
    ("SALES_QUOTES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "REPORT_PDF", "DOWNLOAD_PDF", "CONVERT_TO_ORDER", "CONVERT_TO_INVOICE", "CANCEL"]),
    ("SALES_ORDERS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "REPORT_PDF", "DOWNLOAD_PDF", "CONFIRM", "CONVERT_TO_INVOICE", "CANCEL"]),
    ("PURCHASES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "REPORT_PDF", "DOWNLOAD_PDF", "CONFIRM", "CANCEL"]),
    ("CATALOG_PRODUCTS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "COMMERCIAL_CATALOG_PDF"]),
    ("CATALOG_CATEGORIES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("CATALOG_PRICES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("INVENTORY_WAREHOUSES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "VIEW_STOCK", "MOVEMENT_HISTORY", "RECORD_ENTRY", "RECORD_EXIT", "REPORT_STOCK", "REPORT_MOVEMENTS"]),
    ("SALES_INVOICES_INVOICES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "REPORT_PDF", "DOWNLOAD_PDF", "CONFIRM", "CANCEL", "DUPLICATE"]),
    ("SALES_INVOICES_RETURNS", &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE"]),
    ("SALES_INVOICES_CREDIT_NOTES", &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE"]),
    ("SALES_INVOICES_DEBIT_NOTES", &["VIEW_LIST", "VIEW_DETAIL", "DELETE", "CREATE"]),
    ("FINANCE_TREASURY_RECEIVABLES", &["VIEW_LIST", "VIEW_DEBT", "REPORT_PDF", "PAY_ALL", "PARTIAL_PAYMENT", "PAY_DIRECT", "PAY_WITH_VALIDATION", "REFUND", "ADVANCE", "APPROVE_PAYMENT", "REJECT_PAYMENT", "EDIT", "DELETE"]),
    ("FINANCE_TREASURY_PAYABLES", &["VIEW_LIST", "VIEW_DEBT", "REPORT_PDF", "PAY_ALL", "PARTIAL_PAYMENT", "PAY_DIRECT", "PAY_WITH_VALIDATION", "REFUND", "ADVANCE", "APPROVE_PAYMENT", "REJECT_PAYMENT", "EDIT", "DELETE"]),
    ("FINANCE_TREASURY_PAYMENT_METHODS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("CONTACTS_CUSTOMERS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE", "VIEW_BALANCE", "BALANCE"]),
    ("CONTACTS_SUPPLIERS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("DASHBOARD", &["VIEW"]),
    ("USERS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("ROLES", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("DEPARTMENTS", &["VIEW_LIST", "VIEW_DETAIL", "EDIT", "DELETE", "CREATE"]),
    ("COMPANY", &["VIEW", "EDIT"]),
    ("AUDIT_TRAIL", &["VIEW_LIST"]),
    ("SYSTEM", &["TOGGLE_ACTIVE"]),
    ("PORTAL_DASHBOARD", &["VIEW"]),
    ("PORTAL_PRODUCTS", &["VIEW_LIST", "COMMERCIAL_CATALOG_PDF"]),
    ("PORTAL_QUOTES", &["VIEW_LIST", "VIEW_DETAIL", "CREATE", "EDIT", "CANCEL", "CONVERT_TO_ORDER"]),
    ("PORTAL_ORDERS", &["VIEW_LIST", "VIEW_DETAIL", "CREATE", "EDIT", "CONFIRM", "CANCEL"]),
    ("PORTAL_INVOICES", &["VIEW_LIST", "VIEW_DETAIL"]),
    ("PORTAL_PAYMENTS", &["VIEW_LIST", "VIEW_DETAIL", "CREATE", "PAY_ALL", "PARTIAL_PAYMENT", "PAY_DIRECT"]),
    ("PORTAL_PROFILE", &["VIEW_LIST", "EDIT"]),
];

pub fn module_actions() -> &'static [(&'static str, &'static [&'static str])] {
    MODULES
}

pub fn actions_for(module: &str) -> Option<&'static [&'static str]> {
    MODULES.iter().find(|(name, _)| *name == module).map(|(_, actions)| *actions)
}

pub fn modules_map() -> HashMap<&'static str, &'static [&'static str]> {
    MODULES.iter().copied().collect()
}

pub fn parse_code(code: &str) -> Option<(&'static str, &'static str)> {
    for (module, actions) in MODULES {
        if let Some(action) = code.strip_prefix(module).and_then(|rest| rest.strip_prefix('_')) {
            if let Some(found) = actions.iter().find(|candidate| **candidate == action) {
                return Some((module, found));
            }
        }
    }
    None
}

pub fn is_valid_code(code: &str) -> bool {
    parse_code(code).is_some()
}

pub fn is_valid_permission(module: &str, action: &str) -> bool {
    actions_for(module).is_some_and(|actions| actions.contains(&action))
}

pub fn require_module_roots(codes: &[String]) -> Result<(), String> {
    let mut grouped: HashMap<&str, HashSet<&str>> = HashMap::new();
    for code in codes {
        let Some((module, action)) = parse_code(code) else {
            return Err(format!("Unsupported permission: {code}"));
        };
        grouped.entry(module).or_default().insert(action);
    }
    for (module, actions) in grouped {
        let Some(valid) = actions_for(module) else {
            return Err(format!("Unsupported permission module: {module}"));
        };
        if valid.contains(&"VIEW_LIST") && !actions.contains("VIEW_LIST") {
            let child = actions.iter().min().copied().unwrap_or("");
            return Err(format!(
                "{module}_{child} requires {module}_VIEW_LIST"
            ));
        }
    }
    Ok(())
}

pub fn codes_for_modules() -> Vec<String> {
    MODULES
        .iter()
        .flat_map(|(module, actions)| actions.iter().map(move |action| format!("{module}_{action}")))
        .collect()
}
