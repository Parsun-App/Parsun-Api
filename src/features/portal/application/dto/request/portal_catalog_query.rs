use uuid::Uuid;

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct PortalCatalogQuery {
    pub category_ids: Option<String>,
}

impl PortalCatalogQuery {
    pub fn parsed_category_ids(&self) -> Result<Option<Vec<Uuid>>, String> {
        let Some(raw) = self.category_ids.as_deref() else {
            return Ok(None);
        };
        let ids: Vec<&str> = raw
            .split(',')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .collect();
        if ids.is_empty() {
            return Ok(None);
        }
        let mut parsed = Vec::with_capacity(ids.len());
        for value in ids {
            let id = Uuid::parse_str(value).map_err(|_| format!("Invalid category id: {value}"))?;
            parsed.push(id);
        }
        Ok(Some(parsed))
    }
}
