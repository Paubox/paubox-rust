use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// An event definition: a name automations can trigger on, with an optional schema.
#[derive(Debug, Clone, Deserialize)]
pub struct EventDefinition {
    /// Object type, always `event`.
    #[serde(default)]
    pub object: String,
    /// Event id (UUID).
    pub id: String,
    /// Event name, compared exactly.
    pub name: String,
    /// Optional schema for the event's payload.
    #[serde(default)]
    pub schema: Option<Value>,
    /// `true` for built-in events, which can't be edited or deleted.
    #[serde(default)]
    pub system: bool,
    /// When the event was defined (RFC 3339).
    pub created_at: String,
    /// When the event was last changed (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Filters and paging for [`list_events`](PauboxClient::list_events).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListEventsParams {
    /// Only system (`true`) or custom (`false`) events.
    pub system: Option<bool>,
    /// Only events whose name contains this text, ignoring case.
    pub search: Option<String>,
    /// Page size, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Cursor: the last `id` of the previous page. Not with `before`.
    pub after: Option<String>,
    /// Cursor: the first `id` of the next page. Not with `after`.
    pub before: Option<String>,
}

/// Body for [`create_event`](PauboxClient::create_event).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateEvent {
    /// Event name, 1–100 characters; not a UUID and not starting with a reserved prefix (`contact.`, `contact_import.`, `email.`, `broadcast.`, `automation.`).
    pub name: String,
    /// Optional schema for the event's payload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<Value>,
}

/// Body for [`update_event`](PauboxClient::update_event). Only the schema can change.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateEvent {
    /// New schema; `Value::Null` clears it.
    pub schema: Value,
}

/// Body for [`send_event`](PauboxClient::send_event).
///
/// Set exactly one of `contact_id`, `email` or `segment_id`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SendEvent {
    /// Event name. Required.
    pub event: String,
    /// Contact the event is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    /// Email address of the contact the event is for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Send the event to every current member of this segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    /// The event's fields; automations read them as `event.<field>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    /// With `email`: create the contact (or restore a recently deleted one) instead of answering 404.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_contact: Option<bool>,
    /// First name for a contact made by `create_contact`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Last name for a contact made by `create_contact`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
}

/// Acknowledgement that an event was accepted for processing.
#[derive(Debug, Clone, Deserialize)]
pub struct SendEventResult {
    /// Object type, always `event`.
    #[serde(default)]
    pub object: String,
    /// The event name.
    pub event: String,
    /// The contact the event is for, including one `create_contact` created or restored.
    #[serde(default)]
    pub contact_id: Option<String>,
    /// The segment the event is fanned out to, when sent with `segment_id`.
    #[serde(default)]
    pub segment_id: Option<String>,
    /// With `segment_id`, the members counted at the request.
    #[serde(default)]
    pub contacts_count: Option<i64>,
}

impl PauboxClient {
    /// List event definitions, including the built-in system events, newest first (`GET /events`).
    pub async fn list_events(
        &self,
        params: &ListEventsParams,
    ) -> Result<List<EventDefinition>, PauboxError> {
        let url = url_with_query(self, &["events"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Define a custom event (`POST /events`).
    pub async fn create_event(&self, event: &CreateEvent) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["events"])?;
        send(self, self.http.post(url).json(event)).await
    }

    /// Record an event for a contact, an email address or a segment's members (`POST /events/send`).
    ///
    /// Matching automations start in the background; the API answers 202.
    pub async fn send_event(&self, event: &SendEvent) -> Result<SendEventResult, PauboxError> {
        let url = url(self, &["events", "send"])?;
        send(self, self.http.post(url).json(event)).await
    }

    /// Retrieve an event definition by id or name (`GET /events/{id}`).
    pub async fn get_event(&self, id_or_name: &str) -> Result<EventDefinition, PauboxError> {
        let url = url(self, &["events", id_or_name])?;
        send(self, self.http.get(url)).await
    }

    /// Replace an event's schema (`PATCH /events/{id}`). System events are a 409.
    pub async fn update_event(
        &self,
        id_or_name: &str,
        changes: &UpdateEvent,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["events", id_or_name])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete a custom event (`DELETE /events/{id}`).
    ///
    /// Refused with 409 for a system event or while an enabled automation uses it.
    pub async fn delete_event(&self, id_or_name: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["events", id_or_name])?;
        send(self, self.http.delete(url)).await
    }
}
