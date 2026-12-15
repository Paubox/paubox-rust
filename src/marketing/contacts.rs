use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    send, url, url_with_query, Deleted, List, ListParams, ObjectRef, SegmentInput,
    TopicSubscriptionInput,
};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct ContactSummary {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub email: String,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub unsubscribed: bool,
    pub created_at: String,
    #[serde(default)]
    pub deleted_at: Option<String>,
    #[serde(default)]
    pub restorable_until: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Contact {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub email: String,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub unsubscribed: bool,
    #[serde(default)]
    pub properties: BTreeMap<String, TypedPropertyValue>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub deleted_at: Option<String>,
    #[serde(default)]
    pub restorable_until: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TypedPropertyValue {
    pub value: Value,
    #[serde(rename = "type")]
    pub value_type: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreatedContact {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(default)]
    pub restored: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DeletedContact {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(default)]
    pub deleted: bool,
    #[serde(default)]
    pub restorable_until: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListContactsParams {
    pub segment_id: Option<String>,
    pub search: Option<String>,
    pub deleted: Option<bool>,
    pub status: Vec<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateContact {
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<SegmentInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<TopicSubscriptionInput>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateContact {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactSegment {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub segment_type: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactTopic {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub subscription: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateContactTopics {
    pub topics: Vec<TopicSubscriptionInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ActivityItem {
    pub id: String,
    #[serde(rename = "type")]
    pub activity_type: String,
    pub occurred_at: String,
    #[serde(default)]
    pub data: Value,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListContactActivityParams {
    #[serde(rename = "type")]
    pub activity_type: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactEngagement {
    #[serde(default)]
    pub object: String,
    pub contact_id: String,
    #[serde(default)]
    pub window_days: i64,
    #[serde(default)]
    pub delivered: i64,
    #[serde(default)]
    pub opened: i64,
    #[serde(default)]
    pub clicked: i64,
    #[serde(default)]
    pub open_rate: f64,
    #[serde(default)]
    pub click_rate: f64,
    #[serde(default)]
    pub last_opened_at: Option<String>,
    #[serde(default)]
    pub last_clicked_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConsentRecord {
    pub id: String,
    pub occurred_at: String,
    pub scope: String,
    #[serde(default)]
    pub topic_id: Option<String>,
    pub action: String,
    pub source: ConsentSource,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConsentSource {
    #[serde(rename = "type")]
    pub source_type: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub broadcast_id: Option<String>,
}

impl PauboxClient {
    pub async fn list_contacts(
        &self,
        params: &ListContactsParams,
    ) -> Result<List<ContactSummary>, PauboxError> {
        let url = url_with_query(self, &["contacts"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_contact(
        &self,
        contact: &CreateContact,
    ) -> Result<CreatedContact, PauboxError> {
        let url = url(self, &["contacts"])?;
        send(self, self.http.post(url).json(contact)).await
    }

    pub async fn get_contact(&self, contact: &str) -> Result<Contact, PauboxError> {
        let url = url(self, &["contacts", contact])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_contact(
        &self,
        contact: &str,
        changes: &UpdateContact,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_contact(&self, contact: &str) -> Result<DeletedContact, PauboxError> {
        let url = url(self, &["contacts", contact])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn restore_contact(&self, contact: &str) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact, "restore"])?;
        send(self, self.http.post(url)).await
    }

    pub async fn list_contact_segments(
        &self,
        contact: &str,
        params: &ListParams,
    ) -> Result<List<ContactSegment>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "segments"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn add_contact_to_segment(
        &self,
        contact: &str,
        segment_id: &str,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact, "segments", segment_id])?;
        send(self, self.http.post(url)).await
    }

    pub async fn remove_contact_from_segment(
        &self,
        contact: &str,
        segment_id: &str,
    ) -> Result<Deleted, PauboxError> {
        let url = url(self, &["contacts", contact, "segments", segment_id])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn list_contact_topics(
        &self,
        contact: &str,
        params: &ListParams,
    ) -> Result<List<ContactTopic>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "topics"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_contact_topics(
        &self,
        contact: &str,
        topics: &UpdateContactTopics,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact, "topics"])?;
        send(self, self.http.patch(url).json(topics)).await
    }

    pub async fn list_contact_activity(
        &self,
        contact: &str,
        params: &ListContactActivityParams,
    ) -> Result<List<ActivityItem>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "activity"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn get_contact_engagement(
        &self,
        contact: &str,
    ) -> Result<ContactEngagement, PauboxError> {
        let url = url(self, &["contacts", contact, "engagement"])?;
        send(self, self.http.get(url)).await
    }

    pub async fn list_contact_consent_history(
        &self,
        contact: &str,
        params: &ListParams,
    ) -> Result<List<ConsentRecord>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "consent-history"], params)?;
        send(self, self.http.get(url)).await
    }
}
