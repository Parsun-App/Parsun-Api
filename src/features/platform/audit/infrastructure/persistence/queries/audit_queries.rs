use laravel::db::{self, AssertSqlSafe};
use serde_json::Value;
use uuid::Uuid;

use crate::features::platform::audit::domain::entity::audit_event::AuditEvent;
use crate::features::platform::audit::domain::repository::audit_query_port::AuditQueryPort;
use crate::features::platform::audit::domain::valueobjects::audit_action;
use crate::features::platform::audit::domain::valueobjects::audit_filter::AuditFilter;
use crate::features::platform::audit::domain::valueobjects::audit_filter_options::{
    ActionCount, ActorCount, AuditFilterOptions, DateRange,
};
use crate::shared::dto::PageResponse;

const COMPANY_ID: &str = "92000000-0000-0000-0000-000000000001";
const SELECT_AUDIT: &str = "SELECT e.id, e.company_id, e.module, e.entity_type, e.entity_id,
        e.entity_label, e.entity_secondary_label, e.action, e.actor_id, e.actor_name,
        NULL::text AS actor_photo_url,
        to_char(e.occurred_at, 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS occurred_at,
        e.description_key, e.description_args, e.metadata, e.source
    FROM audit_events e";

#[derive(Debug, db::FromRow)]
struct AuditRow {
    id: Uuid,
    company_id: Uuid,
    module: String,
    entity_type: String,
    entity_id: Uuid,
    entity_label: String,
    entity_secondary_label: Option<String>,
    action: String,
    actor_id: Option<Uuid>,
    actor_name: String,
    actor_photo_url: Option<String>,
    occurred_at: String,
    description_key: String,
    #[db(json)]
    description_args: Option<Vec<String>>,
    #[db(json)]
    metadata: Option<Value>,
    source: String,
}

impl AuditRow {
    fn into_domain(self) -> AuditEvent {
        AuditEvent {
            id: self.id,
            company_id: self.company_id,
            module: self.module,
            entity_type: self.entity_type,
            entity_id: self.entity_id,
            entity_label: self.entity_label,
            secondary_label: self.entity_secondary_label,
            action: self.action,
            actor_id: self.actor_id,
            actor_name: self.actor_name,
            actor_photo_url: self.actor_photo_url,
            occurred_at: self.occurred_at,
            description_key: self.description_key,
            description_args: self.description_args.unwrap_or_default(),
            metadata: self.metadata.unwrap_or_else(|| Value::Object(serde_json::Map::new())),
            source: self.source,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AuditQueries;

impl AuditQueries {
    pub fn new() -> Self {
        Self
    }

    fn where_clause() -> String {
        format!(
            "WHERE e.company_id = '{COMPANY_ID}'
             AND ($1::text IS NULL OR (e.entity_type = $1 AND e.entity_id = $2::uuid))
             AND ($3::text IS NULL OR e.module = $3)
             AND (jsonb_typeof($4::jsonb) = 'null' OR e.action IN (SELECT jsonb_array_elements_text($4::jsonb)))
             AND ($5::uuid IS NULL OR e.actor_id = $5::uuid)
             AND ($6::text IS NULL OR e.occurred_at >= ($6::text)::date)
             AND ($7::text IS NULL OR e.occurred_at < (($7::text)::date + 1))"
        )
    }

    fn scope_clause() -> String {
        format!(
            "WHERE e.company_id = '{COMPANY_ID}'
             AND ($1::text IS NULL OR (e.entity_type = $1 AND e.entity_id = $2::uuid))
             AND ($3::text IS NULL OR e.module = $3)"
        )
    }
}

impl AuditQueryPort for AuditQueries {
    async fn search(&self, filter: &AuditFilter) -> laravel::Result<PageResponse<AuditEvent>> {
        let entity_type = filter.entity_type.clone();
        let entity_id = filter.entity_id;
        let module = filter
            .module
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let actions = if filter.actions.is_empty() {
            Value::Null
        } else {
            serde_json::to_value(&filter.actions).unwrap_or(Value::Null)
        };
        let actor_id = filter.actor_id;
        let from = filter.from.clone();
        let to = filter.to.clone();
        let size = filter.size;
        let offset = filter.page * filter.size;
        let connection = db::default_connection()?;
        let where_clause = Self::where_clause();

        let count_sql = format!("SELECT COUNT(*) FROM audit_events e {where_clause}");
        let total: i64 = connection
            .query(AssertSqlSafe(count_sql))
            .bind(entity_type.clone())
            .bind(entity_id)
            .bind(module.clone())
            .bind(actions.clone())
            .bind(actor_id)
            .bind(from.clone())
            .bind(to.clone())
            .scalar::<i64>()
            .await?
            .unwrap_or(0);

        let rows_sql = format!("{SELECT_AUDIT} {where_clause} ORDER BY e.occurred_at DESC LIMIT $8 OFFSET $9");
        let rows: Vec<AuditRow> = connection
            .query(AssertSqlSafe(rows_sql))
            .bind(entity_type)
            .bind(entity_id)
            .bind(module)
            .bind(actions)
            .bind(actor_id)
            .bind(from)
            .bind(to)
            .bind(size)
            .bind(offset)
            .select_as()
            .await?;
        let content = rows.into_iter().map(AuditRow::into_domain).collect();
        Ok(PageResponse::new(content, total, size, filter.page))
    }

    async fn find_by_id(&self, id: Uuid) -> laravel::Result<Option<AuditEvent>> {
        let row: Option<AuditRow> = db::query!(
            "SELECT e.id, e.company_id, e.module, e.entity_type, e.entity_id,
                    e.entity_label, e.entity_secondary_label, e.action, e.actor_id, e.actor_name,
                    NULL::text AS actor_photo_url,
                    to_char(e.occurred_at, 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS occurred_at,
                    e.description_key, e.description_args, e.metadata, e.source
             FROM audit_events e
             WHERE e.id = {id} AND e.company_id = '92000000-0000-0000-0000-000000000001'"
        )
        .select_one_as()
        .await?;
        Ok(row.map(AuditRow::into_domain))
    }

    async fn filter_options(
        &self,
        entity_type: Option<&str>,
        entity_id: Option<Uuid>,
        module: Option<&str>,
    ) -> laravel::Result<AuditFilterOptions> {
        let entity_type = entity_type.map(str::to_owned);
        let module = module
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let connection = db::default_connection()?;
        let scope = Self::scope_clause();

        #[derive(Debug, db::FromRow)]
        struct ActionRow {
            action: String,
            count: i64,
        }
        let actions_sql = format!(
            "SELECT e.action AS action, COUNT(*)::bigint AS count FROM audit_events e {scope}
             GROUP BY e.action ORDER BY e.action"
        );
        let action_rows: Vec<ActionRow> = connection
            .query(AssertSqlSafe(actions_sql))
            .bind(entity_type.clone())
            .bind(entity_id)
            .bind(module.clone())
            .select_as()
            .await?;
        let actions = action_rows
            .into_iter()
            .map(|row| ActionCount {
                label_key: audit_action::label_key(&row.action),
                value: row.action,
                count: row.count,
            })
            .collect();

        #[derive(Debug, db::FromRow)]
        struct ActorRow {
            id: Uuid,
            name: String,
            count: i64,
        }
        let actors_sql = format!(
            "SELECT e.actor_id AS id, e.actor_name AS name, COUNT(*)::bigint AS count
             FROM audit_events e {scope} AND e.actor_id IS NOT NULL
             GROUP BY e.actor_id, e.actor_name ORDER BY e.actor_name"
        );
        let actor_rows: Vec<ActorRow> = connection
            .query(AssertSqlSafe(actors_sql))
            .bind(entity_type.clone())
            .bind(entity_id)
            .bind(module.clone())
            .select_as()
            .await?;
        let actors = actor_rows
            .into_iter()
            .map(|row| ActorCount {
                id: row.id,
                name: row.name,
                photo_url: None,
                count: row.count,
            })
            .collect();

        #[derive(Debug, db::FromRow)]
        struct RangeRow {
            min: Option<String>,
            max: Option<String>,
        }
        let range_sql = format!(
            "SELECT to_char(MIN(e.occurred_at), 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS min,
                    to_char(MAX(e.occurred_at), 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS max
             FROM audit_events e {scope}"
        );
        let range: Option<RangeRow> = connection
            .query(AssertSqlSafe(range_sql))
            .bind(entity_type)
            .bind(entity_id)
            .bind(module)
            .select_one_as()
            .await?;
        let date_range = range
            .map(|row| DateRange {
                min: row.min,
                max: row.max,
            })
            .unwrap_or(DateRange { min: None, max: None });

        Ok(AuditFilterOptions {
            actions,
            actors,
            date_range,
        })
    }
}
