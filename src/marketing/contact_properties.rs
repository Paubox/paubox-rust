use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ListParams, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct ContactProperty {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub key: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(rename = "type")]
    pub property_type: String,
    #[serde(default)]
    pub fallback_value: Option<Value>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateContactProperty {
    pub key: String,
    #[serde(rename = "type")]
    pub property_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_value: Option<Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateContactProperty {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_value: Option<Value>,
}

impl PauboxClient {
    pub async fn list_contact_properties(
        &self,
        params: &ListParams,
    ) -> Result<List<ContactProperty>, PauboxError> {
        let url = url_with_query(self, &["contact-properties"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_contact_property(
        &self,
        property: &CreateContactProperty,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contact-properties"])?;
        send(self, self.http.post(url).json(property)).await
    }

    pub async fn get_contact_property(&self, id: &str) -> Result<ContactProperty, PauboxError> {
        let url = url(self, &["contact-properties", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_contact_property(
        &self,
        id: &str,
        changes: &UpdateContactProperty,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contact-properties", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_contact_property(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["contact-properties", id])?;
        send(self, self.http.delete(url)).await
    }
}
