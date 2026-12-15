use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    send, url, url_with_query, ContactSummary, Deleted, List, ListParams, Metrics, ObjectRef,
};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A segment: a static list of contacts, or a dynamic one defined by a filter.
#[derive(Debug, Clone, Deserialize)]
pub struct Segment {
    /// Object type, always `segment`.
    #[serde(default)]
    pub object: String,
    /// Segment id (UUID).
    pub id: String,
    /// Segment name, unique among the account's live segments.
    pub name: String,
    /// `static` or `dynamic` (`type` in the API).
    #[serde(rename = "type")]
    pub segment_type: String,
    /// Filter rules for a dynamic segment; `None` for a static one.
    #[serde(default)]
    pub filter: Option<Value>,
    /// When the segment was created (RFC 3339).
    pub created_at: String,
    /// When the segment was last changed (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
    /// Paubox Forms forms linked to the segment, oldest link first. Empty for dynamic segments.
    #[serde(default)]
    pub forms: Vec<SegmentForm>,
}

/// A Paubox Forms form linked to a segment.
#[derive(Debug, Clone, Deserialize)]
pub struct SegmentForm {
    /// The Paubox Forms id.
    pub form_id: String,
    /// When the form was linked (RFC 3339).
    pub created_at: String,
}

/// Count and sample for an unsaved filter, from [`preview_segment`](PauboxClient::preview_segment).
#[derive(Debug, Clone, Deserialize)]
pub struct SegmentPreview {
    /// Object type, always `segment_preview`.
    #[serde(default)]
    pub object: String,
    /// Contacts matching the filter.
    #[serde(default)]
    pub contacts_count: i64,
    /// The 10 newest matching contacts.
    #[serde(default)]
    pub sample: Vec<ContactSummary>,
}

/// Filters and paging for [`list_segments`](PauboxClient::list_segments).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListSegmentsParams {
    /// Keep only `static` or `dynamic` segments (sent as `type`).
    #[serde(rename = "type")]
    pub segment_type: Option<String>,
    /// Page size, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Cursor: the last `id` of the previous page. Not with `before`.
    pub after: Option<String>,
    /// Cursor: the first `id` of the next page. Not with `after`.
    pub before: Option<String>,
}

/// Query for [`get_segment_metrics`](PauboxClient::get_segment_metrics). Empty vectors are left out.
#[derive(Debug, Clone, Default, Serialize)]
pub struct SegmentMetricsParams {
    /// Any of `all_contacts`, `subscribers`, `unsubscribers`; empty for all.
    pub metrics: Vec<String>,
    /// `segment` for one row per segment; empty for totals only.
    pub dimensions: Vec<String>,
    /// Restrict to these segments.
    pub segment_id: Vec<String>,
}

/// Body for [`create_segment`](PauboxClient::create_segment).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateSegment {
    /// Segment name, trimmed, 1–100 characters, unique among live segments.
    pub name: String,
    /// Filter rules for a dynamic segment; omit for a static segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Value>,
}

/// Body for [`update_segment`](PauboxClient::update_segment). `None` leaves a field unchanged.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSegment {
    /// New segment name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New filter; dynamic segments only (a filter on a static segment is a 422).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Value>,
}

#[derive(Serialize)]
struct PreviewSegmentRequest<'a> {
    filter: &'a Value,
}

#[derive(Serialize)]
struct LinkSegmentFormRequest<'a> {
    form_id: &'a str,
}

impl PauboxClient {
    /// List segments, newest first (`GET /segments`).
    pub async fn list_segments(
        &self,
        params: &ListSegmentsParams,
    ) -> Result<List<Segment>, PauboxError> {
        let url = url_with_query(self, &["segments"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a segment (`POST /segments`).
    pub async fn create_segment(&self, segment: &CreateSegment) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments"])?;
        send(self, self.http.post(url).json(segment)).await
    }

    /// Count and sample the contacts matching a filter without saving it (`POST /segments/preview`).
    pub async fn preview_segment(&self, filter: &Value) -> Result<SegmentPreview, PauboxError> {
        let url = url(self, &["segments", "preview"])?;
        let body = PreviewSegmentRequest { filter };
        send(self, self.http.post(url).json(&body)).await
    }

    /// Get contact counts for segments (`GET /segments/metrics`).
    pub async fn get_segment_metrics(
        &self,
        params: &SegmentMetricsParams,
    ) -> Result<Metrics, PauboxError> {
        let url = url_with_query(self, &["segments", "metrics"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Retrieve a segment (`GET /segments/{id}`).
    pub async fn get_segment(&self, id: &str) -> Result<Segment, PauboxError> {
        let url = url(self, &["segments", id])?;
        send(self, self.http.get(url)).await
    }

    /// Update a segment's name or filter (`PATCH /segments/{id}`).
    pub async fn update_segment(
        &self,
        id: &str,
        changes: &UpdateSegment,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete a segment (`DELETE /segments/{id}`).
    ///
    /// Refused with 409 while another segment, a scheduled broadcast or an enabled automation uses it.
    pub async fn delete_segment(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["segments", id])?;
        send(self, self.http.delete(url)).await
    }

    /// List the contacts in a segment (`GET /segments/{id}/contacts`).
    pub async fn list_segment_contacts(
        &self,
        id: &str,
        params: &ListParams,
    ) -> Result<List<ContactSummary>, PauboxError> {
        let url = url_with_query(self, &["segments", id, "contacts"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Link a Paubox Forms form to a static segment (`POST /segments/{id}/forms`).
    ///
    /// Each submission of the form then creates or updates the contact and adds it to the segment. A form links to at most one segment; a form linked elsewhere is a 409.
    pub async fn link_segment_form(
        &self,
        id: &str,
        form_id: &str,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments", id, "forms"])?;
        let body = LinkSegmentFormRequest { form_id };
        send(self, self.http.post(url).json(&body)).await
    }

    /// Unlink a Paubox Forms form from a segment (`DELETE /segments/{id}/forms/{form_id}`). The segment itself is kept.
    pub async fn unlink_segment_form(
        &self,
        id: &str,
        form_id: &str,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments", id, "forms", form_id])?;
        send(self, self.http.delete(url)).await
    }
}
