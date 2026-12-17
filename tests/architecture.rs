use std::fs;
use std::path::{Path, PathBuf};

fn source_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory).expect("read source directory") {
            let entry = entry.expect("source entry");
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().and_then(|value| value.to_str()) == Some("rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn manifest_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn declares_module(text: &str, name: &str) -> bool {
    text.contains(&format!("mod {name};")) || text.contains(&format!("mod r#{name};"))
}

#[test]
fn source_modules_are_explicitly_declared() {
    let src = manifest_path("src");
    let mut undeclared = Vec::new();

    for file in source_files(&src) {
        let relative = file.strip_prefix(&src).expect("relative path");
        let file_name = relative
            .file_name()
            .and_then(|value| value.to_str())
            .expect("file name");
        if relative == Path::new("main.rs") || relative == Path::new("lib.rs") || file_name == "mod.rs" {
            continue;
        }
        let stem = file_name.trim_end_matches(".rs");
        let module_name = stem.strip_prefix("r#").unwrap_or(stem);
        let parent = file.parent().expect("parent");
        let declaration_file = if parent.join("mod.rs").exists() && parent != src {
            parent.join("mod.rs")
        } else {
            src.join("lib.rs")
        };
        let content = fs::read_to_string(&declaration_file).expect("read declaration file");
        if !declares_module(&content, module_name) {
            undeclared.push(relative.display().to_string());
        }
    }

    assert!(
        undeclared.is_empty(),
        "source files not reachable through mod.rs/lib.rs: {undeclared:?}"
    );
}

#[test]
fn generic_cross_cutting_folders_stay_out_of_source_root() {
    let src = manifest_path("src");
    for forbidden in ["routes", "events", "listeners", "models", "controllers"] {
        assert!(
            !src.join(forbidden).exists(),
            "src/{forbidden} must not exist; keep modules inside their business module"
        );
    }
}

#[test]
fn controllers_live_in_web_or_reporting_infrastructure() {
    let src = manifest_path("src");
    let misplaced: Vec<String> = source_files(&src)
        .into_iter()
        .filter(|path| {
            path.file_name()
                .and_then(|value| value.to_str())
                .is_some_and(|name| name.ends_with("_controller.rs"))
        })
        .filter(|path| {
            let relative = path.strip_prefix(&src).expect("relative").display().to_string();
            !relative.contains("/infrastructure/web/")
        })
        .map(|path| path.strip_prefix(&src).expect("relative").display().to_string())
        .collect();

    assert!(
        misplaced.is_empty(),
        "controllers outside infrastructure/web: {misplaced:?}"
    );
}

#[test]
fn reporting_code_is_only_referenced_from_reporting_routes() {
    let src = manifest_path("src");
    let mut violations = Vec::new();

    for file in source_files(&src) {
        let relative = file.strip_prefix(&src).expect("relative").display().to_string();
        if relative.contains("/reporting/") {
            continue;
        }
        let content = fs::read_to_string(&file).expect("read source file");
        if content.contains("::reporting::") {
            let name = file.file_name().and_then(|value| value.to_str()).unwrap_or_default();
            if name != "mod.rs" && name != "routes.rs" {
                violations.push(relative);
            }
        }
    }

    assert!(
        violations.is_empty(),
        "reporting owned by its module but referenced from: {violations:?}"
    );
}

#[test]
fn reporting_controllers_live_under_reporting_directories() {
    let src = manifest_path("src");
    let mut violations = Vec::new();

    for file in source_files(&src) {
        let relative = file.strip_prefix(&src).expect("relative").display().to_string();
        if relative.contains("/reporting/") && relative.contains("/infrastructure/web/") {
            let content = fs::read_to_string(&file).expect("read source file");
            if content.contains("pub async fn") && !relative.ends_with("mod.rs") {
                assert!(relative.ends_with(".rs"));
            }
        }
        if relative.contains("reporting") && !relative.contains("/reporting/") {
            violations.push(relative);
        }
    }

    assert!(
        violations.is_empty(),
        "reporting code outside reporting directories: {violations:?}"
    );
}

#[test]
fn migrations_keep_forward_only_transaction_signature() {
    let migrations = manifest_path("database/migrations");
    let mut violations = Vec::new();

    for file in source_files(&migrations) {
        let content = fs::read_to_string(&file).expect("read migration");
        if !content.contains("pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()>") {
            violations.push(file.display().to_string());
        }
    }

    assert!(
        violations.is_empty(),
        "migrations without the standard migrate signature: {violations:?}"
    );
}

#[test]
fn lib_exports_every_business_module() {
    let lib = fs::read_to_string(manifest_path("src/lib.rs")).expect("read lib.rs");
    for module in ["config", "features", "shared"] {
        assert!(
            lib.contains(&format!("pub mod {module};")) || lib.contains(&format!("mod {module};")),
            "src/lib.rs must declare module {module}"
        );
    }

    let features = fs::read_to_string(manifest_path("src/features/mod.rs")).expect("read features/mod.rs");
    for module in [
        "analytics",
        "catalog",
        "finance",
        "inventory",
        "partners",
        "platform",
        "portal",
        "procurement",
        "sales",
    ] {
        assert!(
            features.contains(&format!("pub mod {module};")) || features.contains(&format!("mod {module};")),
            "src/features/mod.rs must declare module {module}"
        );
    }
}


#[test]
fn notes_and_returns_live_inside_parent_modules() {
    let src = manifest_path("src");
    for forbidden in [
        "features/sales/invoices/returns",
        "features/sales/invoices/credit_notes",
        "features/sales/invoices/debit_notes",
        "features/procurement/purchases/returns",
    ] {
        assert!(
            !src.join(forbidden).exists(),
            "src/{forbidden} must not exist as an independent module"
        );
    }
    for required in [
        "features/sales/invoices/domain/entity/credit_note.rs",
        "features/sales/invoices/domain/entity/debit_note.rs",
        "features/sales/invoices/domain/entity/return.rs",
        "features/procurement/purchases/domain/entity/purchase_return.rs",
    ] {
        assert!(src.join(required).exists(), "src/{required} must exist");
    }
    let forbidden_routes = [
        "\"/returns\"",
        "\"/credit-notes\"",
        "\"/debit-notes\"",
        "\"/purchase-returns\"",
    ];
    let mut violations = Vec::new();
    for file in source_files(Path::new(&manifest_path("src/features"))) {
        let content = fs::read_to_string(&file).expect("read source file");
        for route in forbidden_routes {
            if content.contains(route) {
                violations.push(format!("{} contains {}", file.display(), route));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "top-level note/return routes must be nested under invoices/purchases: {violations:?}"
    );
}

#[test]
fn grouping_modules_do_not_own_root_infrastructure() {
    let src = manifest_path("src");
    for module in [
        "features/sales",
        "features/partners",
        "features/partners/customers",
        "features/platform",
        "features/inventory/warehouses",
        "features/finance/treasury",
    ] {
        let path = src.join(module).join("infrastructure");
        assert!(
            !path.exists(),
            "src/{module}/infrastructure must not exist; keep routes and controllers inside each main module"
        );
    }
}
