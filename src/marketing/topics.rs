use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, Deleted, List, ListParams, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A subscription topic contacts can opt in to or out of.
#[derive(Debug, Clone, Deserialize)]
pub struct Topic {
    /// Object type, always `topic`.
    #[serde(default)]
    pub object: String,
    /// Topic id (UUID).
    pub id: String,
    /// Topic name, unique per customer.
    pub name: String,
    /// Topic description, if set.
    #[serde(default)]
    pub description: Option<String>,
    /// What a contact with no choice of its own gets: `opt_in` or `opt_out`.
    pub default_subscription: String,
    /// Who sees the topic on the preferences page: `public` (every contact) or `private` (only contacts subscribed to it).
    pub visibility: String,
    /// When the topic was created (RFC 3339).
    pub created_at: String,
}

/// Request body for [`PauboxClient::create_topic`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateTopic {
    /// Topic name (required). Trimmed; unique per customer.
    pub name: String,
    /// Default subscription (required): `opt_in` or `opt_out`. Can't change later.
    pub default_subscription: String,
    /// Topic description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `public` or `private`; defaults to `private`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

/// Request body for [`PauboxClient::update_topic`]. `default_subscription` can't change.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateTopic {
    /// New name. Trimmed; unique per customer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New description; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    /// New visibility: `public` or `private`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

impl PauboxClient {
    /// List topics (`GET /topics`).
    pub async fn list_topics(&self, params: &ListParams) -> Result<List<Topic>, PauboxError> {
        let url = url_with_query(self, &["topics"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a topic (`POST /topics`). A duplicate name is 409 `conflict`.
    pub async fn create_topic(&self, topic: &CreateTopic) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["topics"])?;
        send(self, self.http.post(url).json(topic)).await
    }

    /// Get a topic by id (`GET /topics/{id}`).
    pub async fn get_topic(&self, id: &str) -> Result<Topic, PauboxError> {
        let url = url(self, &["topics", id])?;
        send(self, self.http.get(url)).await
    }

    /// Update a topic (`PATCH /topics/{id}`). Only the fields set on `changes` are sent.
    pub async fn update_topic(
        &self,
        id: &str,
        changes: &UpdateTopic,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["topics", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete a topic (`DELETE /topics/{id}`).
    ///
    /// 409 `conflict` while a scheduled or queued broadcast, or an enabled automation's `send_email` step, uses it. There is no restore.
    pub async fn delete_topic(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["topics", id])?;
        send(self, self.http.delete(url)).await
    }
}
