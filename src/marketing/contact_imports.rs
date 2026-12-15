use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, List, SegmentInput, TopicSubscriptionInput};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A contact import from a CSV file.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactImport {
    /// Object type, always `contact_import`.
    #[serde(default)]
    pub object: String,
    /// Import id (UUID).
    pub id: String,
    /// `awaiting_upload`, `uploaded`, `queued`, `in_progress`, `completed`, `failed` or `stopped`.
    pub status: String,
    /// Name of the uploaded file.
    #[serde(default)]
    pub file_name: Option<String>,
    /// How existing contacts are handled: `upsert` or `skip`.
    #[serde(default)]
    pub on_conflict: Option<String>,
    /// Which columns fill which fields, once the import is started.
    #[serde(default)]
    pub column_map: Option<ColumnMap>,
    /// Static segments the import adds contacts to.
    #[serde(default)]
    pub segments: Vec<SegmentInput>,
    /// Topic subscriptions the import sets.
    #[serde(default)]
    pub topics: Vec<TopicSubscriptionInput>,
    /// Whether contacts the import creates or adds to a segment enter the matching automations.
    #[serde(default)]
    pub trigger_automations: bool,
    /// Row counts so far.
    #[serde(default)]
    pub counts: Option<ImportCounts>,
    /// Link, valid 1 hour, to a CSV of every failed row with an `error` column. `None` in lists.
    #[serde(default)]
    pub failed_rows_url: Option<String>,
    /// Why a `failed` or `stopped` import ended.
    #[serde(default)]
    pub failure_reason: Option<String>,
    /// Presigned upload, valid 1 hour, while `status` is `awaiting_upload`. `None` in lists.
    #[serde(default)]
    pub upload: Option<ImportUpload>,
    /// When the import was created (RFC 3339).
    pub created_at: String,
    /// When a worker first picked the import up.
    #[serde(default)]
    pub started_at: Option<String>,
    /// When the import became `completed`, `failed` or `stopped`.
    #[serde(default)]
    pub completed_at: Option<String>,
}

/// Row counts for a [`ContactImport`]. `total` = `created` + `updated` + `skipped` + `failed`.
#[derive(Debug, Clone, Deserialize)]
pub struct ImportCounts {
    /// Data rows read so far.
    #[serde(default)]
    pub total: i64,
    /// Rows that created a contact.
    #[serde(default)]
    pub created: i64,
    /// Rows that updated an existing contact.
    #[serde(default)]
    pub updated: i64,
    /// Rows skipped as existing contacts.
    #[serde(default)]
    pub skipped: i64,
    /// Rows that failed validation.
    #[serde(default)]
    pub failed: i64,
}

/// Where and how to upload the file for a [`ContactImport`].
#[derive(Debug, Clone, Deserialize)]
pub struct ImportUpload {
    /// Presigned URL to upload the file to.
    pub url: String,
    /// HTTP method to use, always `PUT`.
    pub method: String,
    /// Headers to send with the upload.
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// When the presigned URL expires (RFC 3339).
    pub expires_at: String,
}

/// Which CSV column fills each contact field, by exact header text. Columns not named are ignored.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ColumnMap {
    /// Column holding the email address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Column holding the first name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Column holding the last name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Column holding the unsubscribe flag (`true`, `yes`, `y` or `1` unsubscribes). Imports never resubscribe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<String>,
    /// Property key to column. A key that doesn't exist yet is created at start with its `type`.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub properties: BTreeMap<String, PropertyColumn>,
}

/// The column for one contact property in a [`ColumnMap`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PropertyColumn {
    /// Header text of the column.
    pub column: String,
    /// Property type for a new key: `string` (default), `number`, `boolean` or `date`. Leave out for an existing key.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub property_type: Option<String>,
}

/// The start of an uploaded import file, with a suggested column map.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactImportPreview {
    /// Object type, always `contact_import_preview`.
    #[serde(default)]
    pub object: String,
    /// Import id (UUID).
    pub id: String,
    /// Delimiter detected from the header row: `,`, `;`, tab or `|`.
    #[serde(default)]
    pub delimiter: String,
    /// Header row.
    #[serde(default)]
    pub headers: Vec<String>,
    /// Up to the first 10 data rows, as raw cell text.
    #[serde(default)]
    pub sample: Vec<Vec<String>>,
    /// Suggested column map, based on the header row only.
    #[serde(default)]
    pub suggested_column_map: ColumnMap,
}

/// Filters and paging for [`PauboxClient::list_contact_imports`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListContactImportsParams {
    /// Only imports with this [`ContactImport::status`].
    pub status: Option<String>,
    /// Page size, 1–100.
    pub limit: Option<u32>,
    /// Cursor: the last id of the previous page, to fetch the next (older) page.
    pub after: Option<String>,
    /// Cursor: the first id of the current page, to fetch the previous (newer) page.
    pub before: Option<String>,
}

/// Request body for [`PauboxClient::create_contact_import`] (presigned upload, up to 2 GiB).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateContactImport {
    /// Name of the file to upload.
    pub file_name: String,
    /// `text/csv`, or `application/gzip` for a gzipped CSV.
    pub content_type: String,
    /// Exact size of the file in bytes; any other size is refused at preview and start.
    pub size_bytes: u64,
}

/// Request body for [`PauboxClient::start_contact_import`]. Imports never resubscribe an unsubscribed contact.
#[derive(Debug, Clone, Default, Serialize)]
pub struct StartContactImport {
    /// Which columns fill which fields (required).
    pub column_map: ColumnMap,
    /// `upsert` (default) updates existing contacts; `skip` leaves them untouched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on_conflict: Option<String>,
    /// Static segments to add the imported contacts to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<SegmentInput>>,
    /// Topic subscriptions to set for contacts with no choice of their own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<TopicSubscriptionInput>>,
    /// Let created contacts and new segment members enter the matching automations.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trigger_automations: Option<bool>,
}

impl PauboxClient {
    /// List contact imports, newest first (`GET /contacts/imports`).
    pub async fn list_contact_imports(
        &self,
        params: &ListContactImportsParams,
    ) -> Result<List<ContactImport>, PauboxError> {
        let url = url_with_query(self, &["contacts", "imports"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a contact import with a presigned upload (`POST /contacts/imports`).
    ///
    /// Returns the whole [`ContactImport`] with `status` `awaiting_upload`; upload the file to [`ContactImport::upload`], optionally preview it, then start it.
    pub async fn create_contact_import(
        &self,
        import: &CreateContactImport,
    ) -> Result<ContactImport, PauboxError> {
        let url = url(self, &["contacts", "imports"])?;
        send(self, self.http.post(url).json(import)).await
    }

    /// Get a contact import by id (`GET /contacts/imports/{id}`). Reissues `upload` and `failed_rows_url` where they apply.
    pub async fn get_contact_import(&self, id: &str) -> Result<ContactImport, PauboxError> {
        let url = url(self, &["contacts", "imports", id])?;
        send(self, self.http.get(url)).await
    }

    /// Preview the start of an uploaded import file (`GET /contacts/imports/{id}/preview`).
    ///
    /// The first successful preview moves the import from `awaiting_upload` to `uploaded`. 409 `conflict` when the file hasn't been uploaded.
    pub async fn preview_contact_import(
        &self,
        id: &str,
    ) -> Result<ContactImportPreview, PauboxError> {
        let url = url(self, &["contacts", "imports", id, "preview"])?;
        send(self, self.http.get(url)).await
    }

    /// Start an import with a column map (`POST /contacts/imports/{id}/start`). The import moves to `queued`.
    pub async fn start_contact_import(
        &self,
        id: &str,
        start: &StartContactImport,
    ) -> Result<ContactImport, PauboxError> {
        let url = url(self, &["contacts", "imports", id, "start"])?;
        send(self, self.http.post(url).json(start)).await
    }
}
