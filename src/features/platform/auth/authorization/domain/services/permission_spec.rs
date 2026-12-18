#[derive(Debug, Clone, Copy)]
pub struct PermissionModule {
    pub name: &'static str,
    pub key: &'static str,
    pub actions: &'static [&'static str],
}

impl PermissionModule {
    pub const fn new(name: &'static str, key: &'static str, actions: &'static [&'static str]) -> Self {
        Self { name, key, actions }
    }
}
