use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, List, SegmentInput, TopicSubscriptionInput};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct ContactImport {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub file_name: Option<String>,
    #[serde(default)]
    pub on_conflict: Option<String>,
    #[serde(default)]
    pub column_map: Option<ColumnMap>,
    #[serde(default)]
    pub segments: Vec<SegmentInput>,
    #[serde(default)]
    pub topics: Vec<TopicSubscriptionInput>,
    #[serde(default)]
    pub trigger_automations: bool,
    #[serde(default)]
    pub counts: Option<ImportCounts>,
    #[serde(default)]
    pub failed_rows_url: Option<String>,
    #[serde(default)]
    pub failure_reason: Option<String>,
    #[serde(default)]
    pub upload: Option<ImportUpload>,
    pub created_at: String,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportCounts {
    #[serde(default)]
    pub total: i64,
    #[serde(default)]
    pub created: i64,
    #[serde(default)]
    pub updated: i64,
    #[serde(default)]
    pub skipped: i64,
    #[serde(default)]
    pub failed: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ImportUpload {
    pub url: String,
    pub method: String,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    pub expires_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ColumnMap {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub properties: BTreeMap<String, PropertyColumn>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PropertyColumn {
    pub column: String,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub property_type: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContactImportPreview {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(default)]
    pub delimiter: String,
    #[serde(default)]
    pub headers: Vec<String>,
    #[serde(default)]
    pub sample: Vec<Vec<String>>,
    #[serde(default)]
    pub suggested_column_map: ColumnMap,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListContactImportsParams {
    pub status: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateContactImport {
    pub file_name: String,
    pub content_type: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StartContactImport {
    pub column_map: ColumnMap,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_conflict: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<SegmentInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<TopicSubscriptionInput>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_automations: Option<bool>,
}

impl PauboxClient {
    pub async fn list_contact_imports(
        &self,
        params: &ListContactImportsParams,
    ) -> Result<List<ContactImport>, PauboxError> {
        let url = url_with_query(self, &["contacts", "imports"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_contact_import(
        &self,
        import: &CreateContactImport,
    ) -> Result<ContactImport, PauboxError> {
        let url = url(self, &["contacts", "imports"])?;
        send(self, self.http.post(url).json(import)).await
    }

    pub async fn get_contact_import(&self, id: &str) -> Result<ContactImport, PauboxError> {
        let url = url(self, &["contacts", "imports", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn preview_contact_import(
        &self,
        id: &str,
    ) -> Result<ContactImportPreview, PauboxError> {
        let url = url(self, &["contacts", "imports", id, "preview"])?;
        send(self, self.http.get(url)).await
    }

    pub async fn start_contact_import(
        &self,
        id: &str,
        start: &StartContactImport,
    ) -> Result<ContactImport, PauboxError> {
        let url = url(self, &["contacts", "imports", id, "start"])?;
        send(self, self.http.post(url).json(start)).await
    }
}
