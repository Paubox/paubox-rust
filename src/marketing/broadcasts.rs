use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ListParams, Metrics, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A broadcast as it appears in [`list_broadcasts`](PauboxClient::list_broadcasts).
#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastSummary {
    /// Object type, always `broadcast`.
    #[serde(default)]
    pub object: String,
    /// Broadcast id (UUID).
    pub id: String,
    /// Internal name, separate from the subject.
    #[serde(default)]
    pub name: Option<String>,
    /// Segment the broadcast goes to; `None` once that segment is deleted.
    #[serde(default)]
    pub segment_id: Option<String>,
    /// Topic that limits the audience to its subscribers, if any.
    #[serde(default)]
    pub topic_id: Option<String>,
    /// `draft`, `scheduled`, `queued` (going out), `sent`, `canceled` or `failed`.
    pub status: String,
    /// When the broadcast was created (RFC 3339).
    pub created_at: String,
    /// When a scheduled broadcast will go out (RFC 3339).
    #[serde(default)]
    pub scheduled_at: Option<String>,
    /// When the broadcast was sent (RFC 3339).
    #[serde(default)]
    pub sent_at: Option<String>,
}

/// A broadcast: one email sent to a segment, optionally limited to a topic's subscribers.
#[derive(Debug, Clone, Deserialize)]
pub struct Broadcast {
    /// Object type, always `broadcast`.
    #[serde(default)]
    pub object: String,
    /// Broadcast id (UUID).
    pub id: String,
    /// Internal name, separate from the subject.
    #[serde(default)]
    pub name: Option<String>,
    /// Segment the broadcast goes to; `None` once that segment is deleted.
    #[serde(default)]
    pub segment_id: Option<String>,
    /// Topic that limits the audience to its subscribers, if any.
    #[serde(default)]
    pub topic_id: Option<String>,
    /// `draft`, `scheduled`, `queued` (going out), `sent`, `canceled` or `failed`.
    pub status: String,
    /// Sender as `Name <address>`; the address must be on one of the account's sender domains.
    #[serde(default)]
    pub from: Option<String>,
    /// Reply-to addresses.
    #[serde(default)]
    pub reply_to: Option<Vec<String>>,
    /// Subject line.
    #[serde(default)]
    pub subject: Option<String>,
    /// Preview text shown after the subject in most inboxes.
    #[serde(default)]
    pub preview_text: Option<String>,
    /// Inline HTML content.
    #[serde(default)]
    pub html: Option<String>,
    /// Inline plain-text content.
    #[serde(default)]
    pub text: Option<String>,
    /// Email API template id or alias used instead of inline content.
    #[serde(default)]
    pub template_id: Option<String>,
    /// Published template version pinned when the broadcast was sent or scheduled.
    #[serde(default)]
    pub template_version_id: Option<String>,
    /// Number of recipients, set when the broadcast starts.
    #[serde(default)]
    pub recipients_count: Option<i64>,
    /// Why the broadcast stopped, set when `status` is `failed`.
    #[serde(default)]
    pub failure_reason: Option<String>,
    /// When the broadcast was created (RFC 3339).
    pub created_at: String,
    /// When the broadcast was last changed (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
    /// When a scheduled broadcast will go out (RFC 3339).
    #[serde(default)]
    pub scheduled_at: Option<String>,
    /// When the broadcast was sent (RFC 3339).
    #[serde(default)]
    pub sent_at: Option<String>,
    /// When a queued broadcast was canceled (RFC 3339).
    #[serde(default)]
    pub canceled_at: Option<String>,
}

/// Filters and paging for [`list_broadcasts`](PauboxClient::list_broadcasts).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListBroadcastsParams {
    /// Keep only broadcasts in this status (`draft`, `scheduled`, `queued`, `sent`, `canceled` or `failed`).
    pub status: Option<String>,
    /// Page size, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Cursor: the last `id` of the previous page. Not with `before`.
    pub after: Option<String>,
    /// Cursor: the first `id` of the next page. Not with `after`.
    pub before: Option<String>,
}

/// Body for [`create_broadcast`](PauboxClient::create_broadcast). A new broadcast is always a draft.
///
/// Content is `html` and/or `text`, or a `template_id`; a `template_id` together with `html`, `text` or `preview_text` is a 422.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateBroadcast {
    /// Segment to send to. Required.
    pub segment_id: String,
    /// Sender as `Name <address>`. Required.
    pub from: String,
    /// Subject line, trimmed, 1–998 characters. Required.
    pub subject: String,
    /// Internal name, separate from the subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Send only to contacts subscribed to this topic.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<String>,
    /// Reply-to addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Vec<String>>,
    /// Preview text shown after the subject in most inboxes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Inline HTML content (Handlebars).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Inline plain-text content (Handlebars).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Email API template id or alias, instead of `html`, `text` and `preview_text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<String>,
}

/// Body for [`update_broadcast`](PauboxClient::update_broadcast). Drafts only.
///
/// `None` leaves a field unchanged; for `Option<Option<_>>` fields `Some(None)` clears it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateBroadcast {
    /// New internal name, or `Some(None)` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Option<String>>,
    /// New segment to send to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    /// New topic, or `Some(None)` to send to the whole segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic_id: Option<Option<String>>,
    /// New sender as `Name <address>`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// New reply-to addresses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Vec<String>>,
    /// New subject line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// New preview text, or `Some(None)` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<Option<String>>,
    /// New inline HTML, or `Some(None)` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<Option<String>>,
    /// New inline plain text, or `Some(None)` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Option<String>>,
    /// New template id or alias, or `Some(None)` to clear it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub template_id: Option<Option<String>>,
}

/// Query for [`get_broadcast_metrics`](PauboxClient::get_broadcast_metrics). Empty vectors are left out.
#[derive(Debug, Clone, Default, Serialize)]
pub struct BroadcastMetricsParams {
    /// Start of the range: `YYYY-MM-DD` or RFC 3339. Defaults to 6 days before `end_date`.
    pub start_date: Option<String>,
    /// End of the range: `YYYY-MM-DD` or RFC 3339. Defaults to now.
    pub end_date: Option<String>,
    /// IANA time zone for date-only bounds and period boundaries.
    pub timezone: Option<String>,
    /// Period size: `hourly`, `daily` (default), `weekly` or `monthly`.
    pub granularity: Option<String>,
    /// Metrics to return; empty for all.
    pub metrics: Vec<String>,
    /// Row breakdown: any of `period`, `broadcast`, `domain`. Empty for totals only.
    pub dimensions: Vec<String>,
    /// Restrict to these broadcasts (up to 100).
    pub broadcast_id: Vec<String>,
    /// Restrict to broadcasts whose `from` address is on these domains.
    pub domain: Vec<String>,
}

/// Who a broadcast would reach if sent now, from [`get_broadcast_audience`](PauboxClient::get_broadcast_audience).
#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastAudience {
    /// Object type, always `broadcast_audience`.
    #[serde(default)]
    pub object: String,
    /// The broadcast this audience is for.
    pub broadcast_id: String,
    /// The broadcast's segment.
    pub segment: NamedRef,
    /// The broadcast's topic, if any.
    #[serde(default)]
    pub topic: Option<NamedRef>,
    /// Contacts who would receive it now, excluding those counted in `excluded`.
    #[serde(default)]
    pub recipients_count: i64,
    /// Segment members left out, each counted under the first reason that applies.
    pub excluded: AudienceExclusions,
    /// When the audience was counted (RFC 3339).
    pub computed_at: String,
}

/// An id with its display name.
#[derive(Debug, Clone, Deserialize)]
pub struct NamedRef {
    /// Resource id (UUID).
    pub id: String,
    /// Resource name.
    pub name: String,
}

/// Segment members left out of a broadcast's audience, by reason.
#[derive(Debug, Clone, Deserialize)]
pub struct AudienceExclusions {
    /// Contacts who are unsubscribed.
    #[serde(default)]
    pub unsubscribed: i64,
    /// Contacts not subscribed to the broadcast's topic.
    #[serde(default)]
    pub topic_opted_out: i64,
    /// Always `None` for now; Email API suppressions are not subtracted here.
    #[serde(default)]
    pub suppressed: Option<i64>,
}

/// Body for [`preview_broadcast`](PauboxClient::preview_broadcast).
#[derive(Debug, Clone, Default, Serialize)]
pub struct PreviewBroadcast {
    /// Render with this live contact's values, with property fallbacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
    /// Values that replace single keys after the contact's values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_values: Option<BTreeMap<String, Value>>,
}

/// A broadcast rendered by the Email API, including any unsubscribe footer it adds.
#[derive(Debug, Clone, Deserialize)]
pub struct RenderedEmail {
    /// Object type, always `rendered_email`.
    #[serde(default)]
    pub object: String,
    /// Rendered subject line.
    pub subject: String,
    /// Rendered preview text.
    #[serde(default)]
    pub preview_text: Option<String>,
    /// Rendered HTML.
    pub html: String,
    /// Rendered plain text.
    #[serde(default)]
    pub text: Option<String>,
}

/// Body for [`test_broadcast`](PauboxClient::test_broadcast).
#[derive(Debug, Clone, Default, Serialize)]
pub struct TestBroadcast {
    /// Addresses to send the test to (up to 5).
    pub to: Vec<String>,
    /// Values that replace single keys after each address's contact values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub test_values: Option<BTreeMap<String, Value>>,
}

/// Outcome of a test send, one entry per address.
#[derive(Debug, Clone, Deserialize)]
pub struct TestSendResult {
    /// Object type, always `list`.
    #[serde(default)]
    pub object: String,
    /// One outcome per address.
    #[serde(default)]
    pub data: Vec<TestSendOutcome>,
}

/// Outcome of a test send to one address.
#[derive(Debug, Clone, Deserialize)]
pub struct TestSendOutcome {
    /// The address.
    pub to: String,
    /// `staged` (handed to the Email API) or `rejected`.
    pub status: String,
    /// Email API message id, when `staged`.
    #[serde(default)]
    pub message_id: Option<String>,
    /// Why it was refused, when `rejected`.
    #[serde(default)]
    pub reason: Option<String>,
}

/// Body for [`send_broadcast`](PauboxClient::send_broadcast).
#[derive(Debug, Clone, Default, Serialize)]
pub struct SendBroadcast {
    /// Send later: an RFC 3339 timestamp or `in <n> <unit>` (`min(s)`, `minute(s)`, `hour(s)`, `day(s)`). `None` sends now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<String>,
    /// Audience count the sender approved; the send is refused with 409 if the audience has grown more than 5% past it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_recipients_count: Option<i64>,
}

/// A broadcast's status after a send or cancel.
#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastStatusResult {
    /// Object type, always `broadcast`.
    #[serde(default)]
    pub object: String,
    /// Broadcast id (UUID).
    pub id: String,
    /// Status after the call.
    pub status: String,
    /// For `scheduled`, the resolved send time in UTC.
    #[serde(default)]
    pub scheduled_at: Option<String>,
}

/// Optional filters and paging for [`list_broadcast_recipients`](PauboxClient::list_broadcast_recipients). The required recipient type is a separate argument.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListBroadcastRecipientsParams {
    /// Recipients whose email contains this value, ignoring case.
    pub email: Option<String>,
    /// `permanent`, `transient` or `undetermined`; only with type `bounced`.
    pub bounce_type: Option<String>,
    /// Who clicked this link; only with type `clicked`.
    pub url: Option<String>,
    /// Page size, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Cursor: the last `id` of the previous page. Not with `before`.
    pub after: Option<String>,
    /// Cursor: the first `id` of the next page. Not with `after`.
    pub before: Option<String>,
}

/// A recipient of a broadcast for one event type.
#[derive(Debug, Clone, Deserialize)]
pub struct BroadcastRecipient {
    /// Cursor for paging.
    pub id: String,
    /// The contact; `None` once the contact is erased.
    #[serde(default)]
    pub contact_id: Option<String>,
    /// Recipient email address.
    pub email: String,
    /// Every open (type `opened`) or click (type `clicked`), repeats included.
    #[serde(default)]
    pub count: Option<i64>,
    /// `permanent`, `transient` or `undetermined`; only with type `bounced`.
    #[serde(default)]
    pub bounce_type: Option<String>,
    /// Links this recipient clicked; only with type `clicked`.
    #[serde(default)]
    pub clicked_links: Vec<RecipientClickedLink>,
    /// When the recipient first had this event (RFC 3339).
    #[serde(default)]
    pub first_occurred_at: Option<String>,
}

/// A link one recipient clicked.
#[derive(Debug, Clone, Deserialize)]
pub struct RecipientClickedLink {
    /// The link URL.
    pub url: String,
    /// Clicks by this recipient, repeats included.
    #[serde(default)]
    pub clicks: i64,
}

/// A link in a broadcast with its click counts. Machine clicks (link scanners) are left out.
#[derive(Debug, Clone, Deserialize)]
pub struct ClickedLink {
    /// Cursor for paging.
    pub id: String,
    /// The link URL.
    pub url: String,
    /// Every click, repeats included.
    #[serde(default)]
    pub clicks: i64,
    /// Recipients who clicked.
    #[serde(default)]
    pub unique_clicks: i64,
}

impl PauboxClient {
    /// List broadcasts, newest first (`GET /broadcasts`).
    pub async fn list_broadcasts(
        &self,
        params: &ListBroadcastsParams,
    ) -> Result<List<BroadcastSummary>, PauboxError> {
        let url = url_with_query(self, &["broadcasts"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a draft broadcast (`POST /broadcasts`).
    ///
    /// Nothing is sent; check [`get_broadcast_audience`](PauboxClient::get_broadcast_audience) and then call [`send_broadcast`](PauboxClient::send_broadcast).
    pub async fn create_broadcast(
        &self,
        broadcast: &CreateBroadcast,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["broadcasts"])?;
        send(self, self.http.post(url).json(broadcast)).await
    }

    /// Get delivery and engagement metrics for broadcasts (`GET /broadcasts/metrics`).
    pub async fn get_broadcast_metrics(
        &self,
        params: &BroadcastMetricsParams,
    ) -> Result<Metrics, PauboxError> {
        let url = url_with_query(self, &["broadcasts", "metrics"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Retrieve a broadcast (`GET /broadcasts/{id}`).
    pub async fn get_broadcast(&self, id: &str) -> Result<Broadcast, PauboxError> {
        let url = url(self, &["broadcasts", id])?;
        send(self, self.http.get(url)).await
    }

    /// Update a draft broadcast (`PATCH /broadcasts/{id}`). Any other status is a 409.
    pub async fn update_broadcast(
        &self,
        id: &str,
        changes: &UpdateBroadcast,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["broadcasts", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete a draft or scheduled broadcast (`DELETE /broadcasts/{id}`). A scheduled broadcast is canceled and never sent.
    pub async fn delete_broadcast(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["broadcasts", id])?;
        send(self, self.http.delete(url)).await
    }

    /// Copy a broadcast in any status into a new draft (`POST /broadcasts/{id}/duplicate`).
    pub async fn duplicate_broadcast(&self, id: &str) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["broadcasts", id, "duplicate"])?;
        send(self, self.http.post(url)).await
    }

    /// Count who would receive a broadcast if sent now (`GET /broadcasts/{id}/audience`).
    pub async fn get_broadcast_audience(&self, id: &str) -> Result<BroadcastAudience, PauboxError> {
        let url = url(self, &["broadcasts", id, "audience"])?;
        send(self, self.http.get(url)).await
    }

    /// Render a broadcast without sending it (`POST /broadcasts/{id}/preview`).
    pub async fn preview_broadcast(
        &self,
        id: &str,
        preview: &PreviewBroadcast,
    ) -> Result<RenderedEmail, PauboxError> {
        let url = url(self, &["broadcasts", id, "preview"])?;
        send(self, self.http.post(url).json(preview)).await
    }

    /// Send a test of a broadcast to up to 5 addresses (`POST /broadcasts/{id}/test`).
    pub async fn test_broadcast(
        &self,
        id: &str,
        test: &TestBroadcast,
    ) -> Result<TestSendResult, PauboxError> {
        let url = url(self, &["broadcasts", id, "test"])?;
        send(self, self.http.post(url).json(test)).await
    }

    /// Send or schedule a draft broadcast (`POST /broadcasts/{id}/send`).
    ///
    /// Set `expected_recipients_count` to the count from [`get_broadcast_audience`](PauboxClient::get_broadcast_audience) so the send is refused (409) if the audience has grown more than 5% since.
    pub async fn send_broadcast(
        &self,
        id: &str,
        options: &SendBroadcast,
    ) -> Result<BroadcastStatusResult, PauboxError> {
        let url = url(self, &["broadcasts", id, "send"])?;
        send(self, self.http.post(url).json(options)).await
    }

    /// Cancel a broadcast (`POST /broadcasts/{id}/cancel`).
    ///
    /// A `scheduled` broadcast goes back to `draft`; a `queued` one becomes `canceled`, and email already sent is not recalled.
    pub async fn cancel_broadcast(&self, id: &str) -> Result<BroadcastStatusResult, PauboxError> {
        let url = url(self, &["broadcasts", id, "cancel"])?;
        send(self, self.http.post(url)).await
    }

    /// List a broadcast's recipients for one event type (`GET /broadcasts/{id}/recipients`).
    ///
    /// `recipient_type` is required: `sent`, `delivered`, `delivery_delayed`, `opened`, `clicked`, `bounced`, `complained`, `unsubscribed`, `suppressed`, `failed` or `canceled`. An empty value returns [`PauboxError::Validation`] before any request.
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

    /// List a broadcast's links with click counts, most clicked first (`GET /broadcasts/{id}/clicked-links`).
    pub async fn list_broadcast_clicked_links(
        &self,
        id: &str,
        params: &ListParams,
    ) -> Result<List<ClickedLink>, PauboxError> {
        let url = url_with_query(self, &["broadcasts", id, "clicked-links"], params)?;
        send(self, self.http.get(url)).await
    }
}
