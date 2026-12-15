use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ListParams, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A custom contact property.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactProperty {
    /// Object type, always `contact_property`.
    #[serde(default)]
    pub object: String,
    /// Property id (UUID).
    pub id: String,
    /// Key used in merge tags as `{{contact.<key>}}`. Letters, digits and underscores; case-sensitive.
    pub key: String,
    /// Display name, if set.
    #[serde(default)]
    pub label: Option<String>,
    /// Property type: `string`, `number`, `boolean` or `date`.
    #[serde(rename = "type")]
    pub property_type: String,
    /// Value used when a contact has none.
    #[serde(default)]
    pub fallback_value: Option<Value>,
    /// When the property was created (RFC 3339).
    pub created_at: String,
}

/// Request body for [`PauboxClient::create_contact_property`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateContactProperty {
    /// Key (required). Letters, digits and underscores; case-sensitive; not `id`, `email`, `first_name`, `last_name` or `unsubscribed`. Can't change later.
    pub key: String,
    /// Property type (required): `string`, `number`, `boolean` or `date`. Can't change later.
    #[serde(rename = "type")]
    pub property_type: String,
    /// Display name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Value used when a contact has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_value: Option<Value>,
}

/// Request body for [`PauboxClient::update_contact_property`]. `key` and `type` can't change.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateContactProperty {
    /// New display name; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Option<String>>,
    /// New fallback value; `Some(Value::Null)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_value: Option<Value>,
}

impl PauboxClient {
    /// List contact properties (`GET /contact-properties`).
    pub async fn list_contact_properties(
        &self,
        params: &ListParams,
    ) -> Result<List<ContactProperty>, PauboxError> {
        let url = url_with_query(self, &["contact-properties"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a contact property (`POST /contact-properties`).
    pub async fn create_contact_property(
        &self,
        property: &CreateContactProperty,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contact-properties"])?;
        send(self, self.http.post(url).json(property)).await
    }

    /// Get a contact property by id (`GET /contact-properties/{id}`).
    pub async fn get_contact_property(&self, id: &str) -> Result<ContactProperty, PauboxError> {
        let url = url(self, &["contact-properties", id])?;
        send(self, self.http.get(url)).await
    }

    /// Update a contact property (`PATCH /contact-properties/{id}`). Only the fields set on `changes` are sent.
    pub async fn update_contact_property(
        &self,
        id: &str,
        changes: &UpdateContactProperty,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contact-properties", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete a contact property and remove its key from every contact (`DELETE /contact-properties/{id}`).
    ///
    /// 409 `conflict` while a segment filter or an automation references the property.
    pub async fn delete_contact_property(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["contact-properties", id])?;
        send(self, self.http.delete(url)).await
    }
}
