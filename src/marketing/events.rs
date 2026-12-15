use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct EventDefinition {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub schema: Option<Value>,
    #[serde(default)]
    pub system: bool,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListEventsParams {
    pub system: Option<bool>,
    pub search: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateEvent {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateEvent {
    pub schema: Value,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SendEvent {
    pub event: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub create_contact: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SendEventResult {
    #[serde(default)]
    pub object: String,
    pub event: String,
    #[serde(default)]
    pub contact_id: Option<String>,
    #[serde(default)]
    pub segment_id: Option<String>,
    #[serde(default)]
    pub contacts_count: Option<i64>,
}

impl PauboxClient {
    pub async fn list_events(
        &self,
        params: &ListEventsParams,
    ) -> Result<List<EventDefinition>, PauboxError> {
        let url = url_with_query(self, &["events"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_event(&self, event: &CreateEvent) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["events"])?;
        send(self, self.http.post(url).json(event)).await
    }

    pub async fn send_event(&self, event: &SendEvent) -> Result<SendEventResult, PauboxError> {
        let url = url(self, &["events", "send"])?;
        send(self, self.http.post(url).json(event)).await
    }

    pub async fn get_event(&self, id_or_name: &str) -> Result<EventDefinition, PauboxError> {
        let url = url(self, &["events", id_or_name])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_event(
        &self,
        id_or_name: &str,
        changes: &UpdateEvent,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["events", id_or_name])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_event(&self, id_or_name: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["events", id_or_name])?;
        send(self, self.http.delete(url)).await
    }
}
