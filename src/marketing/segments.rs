use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    send, url, url_with_query, ContactSummary, Deleted, List, ListParams, Metrics, ObjectRef,
};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct Segment {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub segment_type: String,
    #[serde(default)]
    pub filter: Option<Value>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
    #[serde(default)]
    pub forms: Vec<SegmentForm>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SegmentForm {
    pub form_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SegmentPreview {
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub contacts_count: i64,
    #[serde(default)]
    pub sample: Vec<ContactSummary>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListSegmentsParams {
    #[serde(rename = "type")]
    pub segment_type: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct SegmentMetricsParams {
    pub metrics: Vec<String>,
    pub dimensions: Vec<String>,
    pub segment_id: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateSegment {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter: Option<Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSegment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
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
    pub async fn list_segments(
        &self,
        params: &ListSegmentsParams,
    ) -> Result<List<Segment>, PauboxError> {
        let url = url_with_query(self, &["segments"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_segment(&self, segment: &CreateSegment) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments"])?;
        send(self, self.http.post(url).json(segment)).await
    }

    pub async fn preview_segment(&self, filter: &Value) -> Result<SegmentPreview, PauboxError> {
        let url = url(self, &["segments", "preview"])?;
        let body = PreviewSegmentRequest { filter };
        send(self, self.http.post(url).json(&body)).await
    }

    pub async fn get_segment_metrics(
        &self,
        params: &SegmentMetricsParams,
    ) -> Result<Metrics, PauboxError> {
        let url = url_with_query(self, &["segments", "metrics"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn get_segment(&self, id: &str) -> Result<Segment, PauboxError> {
        let url = url(self, &["segments", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_segment(
        &self,
        id: &str,
        changes: &UpdateSegment,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_segment(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["segments", id])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn list_segment_contacts(
        &self,
        id: &str,
        params: &ListParams,
    ) -> Result<List<ContactSummary>, PauboxError> {
        let url = url_with_query(self, &["segments", id, "contacts"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn link_segment_form(
        &self,
        id: &str,
        form_id: &str,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments", id, "forms"])?;
        let body = LinkSegmentFormRequest { form_id };
        send(self, self.http.post(url).json(&body)).await
    }

    pub async fn unlink_segment_form(
        &self,
        id: &str,
        form_id: &str,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["segments", id, "forms", form_id])?;
        send(self, self.http.delete(url)).await
    }
}
