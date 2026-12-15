use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, List, ListParams};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct Export {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(rename = "type")]
    pub export_type: String,
    #[serde(default)]
    pub layout: Option<String>,
    pub status: String,
    #[serde(default)]
    pub segment_id: Option<String>,
    #[serde(default)]
    pub search: Option<String>,
    #[serde(default)]
    pub contact_status: Option<String>,
    #[serde(default)]
    pub selected_contacts: Option<i64>,
    #[serde(default)]
    pub broadcast_id: Option<String>,
    #[serde(default)]
    pub broadcast_ids: Option<Vec<String>>,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub rows: Option<i64>,
    #[serde(default)]
    pub download_url: Option<String>,
    #[serde(default)]
    pub expires_at: Option<String>,
    #[serde(default)]
    pub failure_reason: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateExport {
    #[serde(rename = "type")]
    pub export_type: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broadcast_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub broadcast_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
}

impl PauboxClient {
    pub async fn list_exports(&self, params: &ListParams) -> Result<List<Export>, PauboxError> {
        let url = url_with_query(self, &["exports"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_export(&self, export: &CreateExport) -> Result<Export, PauboxError> {
        let url = url(self, &["exports"])?;
        send(self, self.http.post(url).json(export)).await
    }

    pub async fn get_export(&self, id: &str) -> Result<Export, PauboxError> {
        let url = url(self, &["exports", id])?;
        send(self, self.http.get(url)).await
    }
}
