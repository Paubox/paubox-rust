use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, Deleted, List, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// An address Paubox will not send marketing email to.
#[derive(Debug, Clone, Deserialize)]
pub struct Suppression {
    /// Object type, always `suppression`.
    #[serde(default)]
    pub object: String,
    /// Suppression id (UUID).
    pub id: String,
    /// Suppressed email address.
    pub email: String,
    /// `bounce`, `complaint`, `manual` or `unsubscribe`, derived from `reason`.
    pub origin: String,
    /// `hard_bounce`, `complaint`, `manual` or `unsubscribe`.
    pub reason: String,
    /// Free-text source of the suppression (`api` by default).
    #[serde(default)]
    pub source: Option<String>,
    /// The message that caused the suppression; `None` for manual and unsubscribe.
    #[serde(default)]
    pub source_id: Option<String>,
    /// When the address was suppressed (RFC 3339).
    pub created_at: String,
    /// When the suppression was last updated (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Filters and paging for [`list_suppressions`](crate::PauboxClient::list_suppressions).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListSuppressionsParams {
    /// Only this origin (`bounce`, `complaint`, `manual`, `unsubscribe`).
    pub origin: Option<String>,
    /// Only this reason (`hard_bounce`, `complaint`, `manual`, `unsubscribe`).
    pub reason: Option<String>,
    /// Page size, 1–100.
    pub limit: Option<u32>,
    /// Cursor: the last id of the previous page, for the next (older) page.
    pub after: Option<String>,
    /// Cursor: the first id of the current page, for the previous (newer) page.
    pub before: Option<String>,
}

/// Body for [`create_suppression`](crate::PauboxClient::create_suppression).
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateSuppression {
    /// Address to suppress.
    pub email: String,
    /// Reason to store; defaults to `manual`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Free-text source; defaults to `api`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

/// Which suppressions [`remove_suppressions`](crate::PauboxClient::remove_suppressions) removes: by email or by id, not both.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoveSuppressions {
    /// Remove by email address.
    Emails(Vec<String>),
    /// Remove by suppression id.
    Ids(Vec<String>),
}

#[derive(Serialize)]
struct AddSuppressionsRequest<'a> {
    emails: &'a [&'a str],
}

#[derive(Deserialize)]
struct DataWrapper<T> {
    data: T,
}

impl PauboxClient {
    /// List suppressions (`GET /suppressions`).
    pub async fn list_suppressions(
        &self,
        params: &ListSuppressionsParams,
    ) -> Result<List<Suppression>, PauboxError> {
        let url = url_with_query(self, &["suppressions"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Suppress an address (`POST /suppressions`).
    ///
    /// Returns the whole [`Suppression`]. Re-adding an address never lowers its reason; an equal or lower re-add returns the existing row unchanged.
    pub async fn create_suppression(
        &self,
        suppression: &CreateSuppression,
    ) -> Result<Suppression, PauboxError> {
        let url = url(self, &["suppressions"])?;
        send(self, self.http.post(url).json(suppression)).await
    }

    /// Retrieve a suppression by id or email address (`GET /suppressions/{suppression}`).
    pub async fn get_suppression(&self, id_or_email: &str) -> Result<Suppression, PauboxError> {
        let url = url(self, &["suppressions", id_or_email])?;
        send(self, self.http.get(url)).await
    }

    /// Remove a suppression by id or email address (`DELETE /suppressions/{suppression}`).
    pub async fn delete_suppression(&self, id_or_email: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["suppressions", id_or_email])?;
        send(self, self.http.delete(url)).await
    }

    /// Suppress up to 100 addresses in one call (`POST /suppressions/batch/add`).
    ///
    /// Each is stored with reason `manual` and source `api`; one entry per input address, in input order. An address already suppressed keeps its reason and id.
    pub async fn add_suppressions(&self, emails: &[&str]) -> Result<Vec<ObjectRef>, PauboxError> {
        let url = url(self, &["suppressions", "batch", "add"])?;
        let body = AddSuppressionsRequest { emails };
        let wrapper: DataWrapper<Vec<ObjectRef>> =
            send(self, self.http.post(url).json(&body)).await?;
        Ok(wrapper.data)
    }

    /// Remove up to 100 suppressions by email or by id (`POST /suppressions/batch/remove`).
    ///
    /// Only rows that existed are returned, in no promised order.
    pub async fn remove_suppressions(
        &self,
        selector: &RemoveSuppressions,
    ) -> Result<Vec<Deleted>, PauboxError> {
        let url = url(self, &["suppressions", "batch", "remove"])?;
        let wrapper: DataWrapper<Vec<Deleted>> =
            send(self, self.http.post(url).json(selector)).await?;
        Ok(wrapper.data)
    }
}
