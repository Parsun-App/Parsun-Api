use crate::features::platform::audit::application::dto::response::audit_action_option_response::AuditActionOptionResponse;
use crate::features::platform::audit::application::dto::response::audit_actor_option_response::AuditActorOptionResponse;
use crate::features::platform::audit::application::dto::response::audit_actor_response::AuditActorResponse;
use crate::features::platform::audit::application::dto::response::audit_date_range_response::AuditDateRangeResponse;
use crate::features::platform::audit::application::dto::response::audit_event_response::AuditEventResponse;
use crate::features::platform::audit::application::dto::response::audit_filter_options_response::AuditFilterOptionsResponse;
use crate::features::platform::audit::domain::entity::audit_event::AuditEvent;
use crate::features::platform::audit::domain::valueobjects::audit_filter_options::AuditFilterOptions;

pub fn to_response(event: &AuditEvent) -> AuditEventResponse {
    AuditEventResponse {
        id: event.id,
        module: event.module.clone(),
        entity_type: event.entity_type.clone(),
        entity_id: event.entity_id,
        entity_label: event.entity_label.clone(),
        secondary_label: event.secondary_label.clone(),
        action: event.action.clone(),
        actor: AuditActorResponse {
            id: event.actor_id,
            name: event.actor_name.clone(),
            photo_url: event.actor_photo_url.clone(),
        },
        occurred_at: event.occurred_at.clone(),
        description_key: event.description_key.clone(),
        description_args: event.description_args.clone(),
        metadata: event.metadata.clone(),
    }
}

pub fn options_to_response(options: AuditFilterOptions) -> AuditFilterOptionsResponse {
    AuditFilterOptionsResponse {
        actions: options
            .actions
            .into_iter()
            .map(|action| AuditActionOptionResponse {
                value: action.value,
                label_key: action.label_key,
                count: action.count,
            })
            .collect(),
        actors: options
            .actors
            .into_iter()
            .map(|actor| AuditActorOptionResponse {
                id: actor.id,
                name: actor.name,
                photo_url: actor.photo_url,
                count: actor.count,
            })
            .collect(),
        date_range: AuditDateRangeResponse {
            min: options.date_range.min,
            max: options.date_range.max,
        },
    }
}
