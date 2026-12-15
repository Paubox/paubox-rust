use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, List, ListParams};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A background export of contacts or broadcast data to a downloadable file.
#[derive(Debug, Clone, Deserialize)]
pub struct Export {
    /// Object type, always `export`.
    #[serde(default)]
    pub object: String,
    /// Export id (UUID).
    pub id: String,
    /// `contacts`, `broadcast_recipients`, `broadcast_report` or `broadcast_analytics`; sent as `type`.
    #[serde(rename = "type")]
    pub export_type: String,
    /// File shape: `standard` (the default) or `classic`.
    #[serde(default)]
    pub layout: Option<String>,
    /// `queued`, then `in_progress`, then `completed` or `failed`; `completed` becomes `expired` at `expires_at`.
    pub status: String,
    /// Segment a `contacts` export is limited to.
    #[serde(default)]
    pub segment_id: Option<String>,
    /// `contacts` only: the trimmed search the file is filtered by.
    #[serde(default)]
    pub search: Option<String>,
    /// `contacts` only: the status the file is limited to.
    #[serde(default)]
    pub contact_status: Option<String>,
    /// `contacts` only: how many `contact_ids` the request named; the ids themselves are not returned.
    #[serde(default)]
    pub selected_contacts: Option<i64>,
    /// Broadcast a `broadcast_recipients` or `broadcast_analytics` export covers.
    #[serde(default)]
    pub broadcast_id: Option<String>,
    /// `broadcast_report` only: the broadcasts in the file, in file order.
    #[serde(default)]
    pub broadcast_ids: Option<Vec<String>>,
    /// `broadcast_report` by range only: the resolved start (RFC 3339 UTC).
    #[serde(default)]
    pub start_date: Option<String>,
    /// `broadcast_report` by range only: the resolved end, inclusive.
    #[serde(default)]
    pub end_date: Option<String>,
    /// Rows in the file, not counting header rows. Set when `completed`.
    #[serde(default)]
    pub rows: Option<i64>,
    /// Link valid for 15 minutes, set on each read of a `completed` export and never in lists.
    #[serde(default)]
    pub download_url: Option<String>,
    /// When the file expires, 7 days after completion (RFC 3339).
    #[serde(default)]
    pub expires_at: Option<String>,
    /// Why the export failed, when `failed`.
    #[serde(default)]
    pub failure_reason: Option<String>,
    /// When the export was created (RFC 3339).
    pub created_at: String,
    /// When the export finished (RFC 3339).
    #[serde(default)]
    pub completed_at: Option<String>,
}

/// Body for [`create_export`](crate::PauboxClient::create_export).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateExport {
    /// `contacts`, `broadcast_recipients`, `broadcast_report` or `broadcast_analytics`; sent as `type`.
    #[serde(rename = "type")]
    pub export_type: String,
    /// File shape: `standard` (the default) or `classic`; `classic` is not available for `broadcast_analytics`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// `contacts` only: only this segment. Omit for all contacts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    /// `contacts` only: `subscribed` or `unsubscribed`. Combines with `segment_id` and `search`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_status: Option<String>,
    /// `contacts` only: 1–100 contact ids. Not with `segment_id`, `search` or `contact_status`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_ids: Option<Vec<String>>,
    /// Required for `broadcast_recipients` and `broadcast_analytics`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broadcast_id: Option<String>,
    /// `broadcast_report` only: 1–20 broadcasts to report on, in file order. Instead of `start_date` and `end_date`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broadcast_ids: Option<Vec<String>>,
    /// `broadcast_report` only, with `end_date`: range start, a `YYYY-MM-DD` date (UTC) or RFC 3339 date-time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    /// `broadcast_report` only, with `start_date`: range end, inclusive; a date covers the whole UTC day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    /// `contacts` only: same rules as the contacts list search (under 3 characters is 422).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl PauboxClient {
    /// List exports, newest first (`GET /exports`).
    ///
    /// Listed exports never carry a `download_url`; read one with [`get_export`](crate::PauboxClient::get_export) to get a link.
    pub async fn list_exports(&self, params: &ListParams) -> Result<List<Export>, PauboxError> {
        let url = url_with_query(self, &["exports"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Start an export in the background (`POST /exports`).
    ///
    /// Returns the whole [`Export`] (HTTP 202); poll [`get_export`](crate::PauboxClient::get_export) until it completes.
    pub async fn create_export(&self, export: &CreateExport) -> Result<Export, PauboxError> {
        let url = url(self, &["exports"])?;
        send(self, self.http.post(url).json(export)).await
    }

    /// Retrieve an export (`GET /exports/{id}`).
    ///
    /// While `completed` it carries a fresh `download_url`, valid for 15 minutes.
    pub async fn get_export(&self, id: &str) -> Result<Export, PauboxError> {
        let url = url(self, &["exports", id])?;
        send(self, self.http.get(url)).await
    }
}
