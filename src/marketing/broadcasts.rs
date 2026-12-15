use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ListParams, Metrics, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastSummary {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub segment_id: Option<String>,
    #[serde(default)]
    pub topic_id: Option<String>,
    pub status: String,
    pub created_at: String,
    #[serde(default)]
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub sent_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Broadcast {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub segment_id: Option<String>,
    #[serde(default)]
    pub topic_id: Option<String>,
    pub status: String,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub reply_to: Option<Vec<String>>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub preview_text: Option<String>,
    #[serde(default)]
    pub html: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub template_id: Option<String>,
    #[serde(default)]
    pub template_version_id: Option<String>,
    #[serde(default)]
    pub recipients_count: Option<i64>,
    #[serde(default)]
    pub failure_reason: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub sent_at: Option<String>,
    #[serde(default)]
    pub canceled_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListBroadcastsParams {
    pub status: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateBroadcast {
    pub segment_id: String,
    pub from: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateBroadcast {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct BroadcastMetricsParams {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub timezone: Option<String>,
    pub granularity: Option<String>,
    pub metrics: Vec<String>,
    pub dimensions: Vec<String>,
    pub broadcast_id: Vec<String>,
    pub domain: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastAudience {
    #[serde(default)]
    pub object: String,
    pub broadcast_id: String,
    pub segment: NamedRef,
    #[serde(default)]
    pub topic: Option<NamedRef>,
    #[serde(default)]
    pub recipients_count: i64,
    pub excluded: AudienceExclusions,
    pub computed_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NamedRef {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AudienceExclusions {
    #[serde(default)]
    pub unsubscribed: i64,
    #[serde(default)]
    pub topic_opted_out: i64,
    #[serde(default)]
    pub suppressed: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct PreviewBroadcast {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_values: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenderedEmail {
    #[serde(default)]
    pub object: String,
    pub subject: String,
    #[serde(default)]
    pub preview_text: Option<String>,
    pub html: String,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct TestBroadcast {
    pub to: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_values: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TestSendResult {
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub data: Vec<TestSendOutcome>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TestSendOutcome {
    pub to: String,
    pub status: String,
    #[serde(default)]
    pub message_id: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SendBroadcast {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_recipients_count: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastStatusResult {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub scheduled_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListBroadcastRecipientsParams {
    pub email: Option<String>,
    pub bounce_type: Option<String>,
    pub url: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastRecipient {
    pub id: String,
    #[serde(default)]
    pub contact_id: Option<String>,
    pub email: String,
    #[serde(default)]
    pub count: Option<i64>,
    #[serde(default)]
    pub bounce_type: Option<String>,
    #[serde(default)]
    pub clicked_links: Vec<RecipientClickedLink>,
    #[serde(default)]
    pub first_occurred_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecipientClickedLink {
    pub url: String,
    #[serde(default)]
    pub clicks: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ClickedLink {
    pub id: String,
    pub url: String,
    #[serde(default)]
    pub clicks: i64,
    #[serde(default)]
    pub unique_clicks: i64,
}

impl PauboxClient {
    pub async fn list_broadcasts(
        &self,
        params: &ListBroadcastsParams,
    ) -> Result<List<BroadcastSummary>, PauboxError> {
        let url = url_with_query(self, &["broadcasts"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_broadcast(
        &self,
        broadcast: &CreateBroadcast,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["broadcasts"])?;
        send(self, self.http.post(url).json(broadcast)).await
    }

    pub async fn get_broadcast_metrics(
        &self,
        params: &BroadcastMetricsParams,
    ) -> Result<Metrics, PauboxError> {
        let url = url_with_query(self, &["broadcasts", "metrics"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn get_broadcast(&self, id: &str) -> Result<Broadcast, PauboxError> {
        let url = url(self, &["broadcasts", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_broadcast(
        &self,
        id: &str,
        changes: &UpdateBroadcast,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["broadcasts", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_broadcast(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["broadcasts", id])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn duplicate_broadcast(&self, id: &str) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["broadcasts", id, "duplicate"])?;
        send(self, self.http.post(url)).await
    }

    pub async fn get_broadcast_audience(&self, id: &str) -> Result<BroadcastAudience, PauboxError> {
        let url = url(self, &["broadcasts", id, "audience"])?;
        send(self, self.http.get(url)).await
    }

    pub async fn preview_broadcast(
        &self,
        id: &str,
        preview: &PreviewBroadcast,
    ) -> Result<RenderedEmail, PauboxError> {
        let url = url(self, &["broadcasts", id, "preview"])?;
        send(self, self.http.post(url).json(preview)).await
    }

    pub async fn test_broadcast(
        &self,
        id: &str,
        test: &TestBroadcast,
    ) -> Result<TestSendResult, PauboxError> {
        let url = url(self, &["broadcasts", id, "test"])?;
        send(self, self.http.post(url).json(test)).await
    }

    pub async fn send_broadcast(
        &self,
        id: &str,
        options: &SendBroadcast,
    ) -> Result<BroadcastStatusResult, PauboxError> {
        let url = url(self, &["broadcasts", id, "send"])?;
        send(self, self.http.post(url).json(options)).await
    }

    pub async fn cancel_broadcast(&self, id: &str) -> Result<BroadcastStatusResult, PauboxError> {
        let url = url(self, &["broadcasts", id, "cancel"])?;
        send(self, self.http.post(url)).await
    }

    pub async fn list_broadcast_recipients(
        &self,
        id: &str,
        recipient_type: &str,
        params: &ListBroadcastRecipientsParams,
    ) -> Result<List<BroadcastRecipient>, PauboxError> {
        if recipient_type.is_empty() {
            return Err(PauboxError::Validation("recipient type is required".into()));
        }
        let mut url = url_with_query(self, &["broadcasts", id, "recipients"], params)?;
        url.query_pairs_mut().append_pair("type", recipient_type);
        send(self, self.http.get(url)).await
    }

    pub async fn list_broadcast_clicked_links(
        &self,
        id: &str,
        params: &ListParams,
    ) -> Result<List<ClickedLink>, PauboxError> {
        let url = url_with_query(self, &["broadcasts", id, "clicked-links"], params)?;
        send(self, self.http.get(url)).await
    }
}
