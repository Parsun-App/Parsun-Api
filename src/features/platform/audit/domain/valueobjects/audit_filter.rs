use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuditFilter {
    pub entity_type: Option<String>,
    pub entity_id: Option<Uuid>,
    pub module: Option<String>,
    pub actions: Vec<String>,
    pub actor_id: Option<Uuid>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: i64,
    pub size: i64,
}

impl AuditFilter {
    pub fn validate(&self) -> Result<(), String> {
        let module = self.module.as_deref().map(str::trim).filter(|value| !value.is_empty());
        if self.entity_type.is_none() && module.is_none() {
            return Err("audit.errors.entityRequired".into());
        }
        if self.entity_type.is_some() && self.entity_id.is_none() {
            return Err("audit.errors.entityRequired".into());
        }
        if let (Some(from), Some(to)) = (self.from.as_deref(), self.to.as_deref()) {
            if from > to {
                return Err("audit.errors.invalidRange".into());
            }
        }
        if self.page < 0 {
            return Err("audit.errors.invalidPage".into());
        }
        if self.size < 1 || self.size > 200 {
            return Err("audit.errors.invalidPageSize".into());
        }
        Ok(())
    }
}
