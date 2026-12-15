//! Paubox Email API marketing resources: contacts, contact properties and
//! imports, segments, topics, events, broadcasts, automations, exports, the
//! audit log, settings, templates and suppressions.
//!
//! Every operation is a method on [`PauboxClient`], using the same API key and
//! base URL (`https://api.paubox.com/v1/email/`) as sending email. This module
//! holds the request and response types.
//!
//! - Lists return [`List`], newest first; page with `limit`, `after` and
//!   `before` ([`ListParams`], or the method's own `List…Params`).
//! - Creates and updates return [`ObjectRef`], except templates, template
//!   folders, suppressions, exports and contact imports, which return the
//!   full resource. Deletes return [`Deleted`].
//! - Errors map onto [`PauboxError::Http`], or [`PauboxError::Auth`] for 401,
//!   carrying the API's error as `"name: message"` (or `"title: details"` for
//!   the templates and suppressions auth format).
//! - Ids in paths are percent-encoded (spaces as `%20`); an empty id, `.` or
//!   `..` is rejected with [`PauboxError::Validation`] before any request is
//!   sent.
//!
//! # Example
//! ```no_run
//! use paubox::marketing::{CreateContact, ListSegmentsParams};
//! use paubox::PauboxClient;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let client = PauboxClient::from_env()?;
//!
//! client
//!     .create_contact(&CreateContact {
//!         email: "jane@example.com".into(),
//!         first_name: Some("Jane".into()),
//!         ..Default::default()
//!     })
//!     .await?;
//!
//! let mut params = ListSegmentsParams { limit: Some(100), ..Default::default() };
//! loop {
//!     let page = client.list_segments(&params).await?;
//!     for segment in &page.data {
//!         println!("{} {}", segment.id, segment.name);
//!     }
//!     match page.data.last() {
//!         Some(last) if page.has_more => params.after = Some(last.id.clone()),
//!         _ => break,
//!     }
//! }
//! # Ok(())
//! # }
//! ```

mod audit_log;
mod automations;
mod broadcasts;
mod contact_imports;
mod contact_properties;
mod contacts;
mod events;
mod exports;
mod segments;
mod settings;
mod suppressions;
mod templates;
mod topics;

pub use audit_log::*;
pub use automations::*;
pub use broadcasts::*;
pub use contact_imports::*;
pub use contact_properties::*;
pub use contacts::*;
pub use events::*;
pub use exports::*;
pub use segments::*;
pub use settings::*;
pub use suppressions::*;
pub use templates::*;
pub use topics::*;

use std::collections::BTreeMap;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A page of results from a list endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct List<T> {
    /// Object type, always `list`.
    #[serde(default)]
    pub object: String,
    /// Whether more items exist beyond this page.
    #[serde(default)]
    pub has_more: bool,
    /// The items on this page.
    #[serde(default = "Vec::new")]
    pub data: Vec<T>,
}

/// Reference returned by most creates and updates.
#[derive(Debug, Clone, Deserialize)]
pub struct ObjectRef {
    /// Object type, e.g. `contact` or `segment`.
    #[serde(default)]
    pub object: String,
    /// Id (UUID) of the created or updated object.
    pub id: String,
}

/// Envelope returned by deletes.
#[derive(Debug, Clone, Deserialize)]
pub struct Deleted {
    /// Object type of the deleted resource.
    #[serde(default)]
    pub object: String,
    /// Id of the deleted object.
    pub id: String,
    /// Always `true`.
    #[serde(default)]
    pub deleted: bool,
}

/// Cursor paging for list methods without filters.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListParams {
    /// Items per page, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Id of the last item on the previous page; not with `before`.
    pub after: Option<String>,
    /// Id of the first item on the next page; not with `after`.
    pub before: Option<String>,
}

/// Broadcast or automation metrics over a date range.
#[derive(Debug, Clone, Deserialize)]
pub struct Metrics {
    /// Object type, always `metrics`.
    #[serde(default)]
    pub object: String,
    /// Resolved start of the range (RFC 3339).
    #[serde(default)]
    pub start_date: Option<String>,
    /// Resolved end of the range (RFC 3339).
    #[serde(default)]
    pub end_date: Option<String>,
    /// `hourly`, `daily`, `weekly` or `monthly`.
    #[serde(default)]
    pub granularity: Option<String>,
    /// The metrics in each row and in `totals`, in order.
    #[serde(default)]
    pub metrics: Vec<String>,
    /// The requested dimensions.
    #[serde(default)]
    pub dimensions: Vec<String>,
    /// Each metric over the whole range and filters.
    #[serde(default)]
    pub totals: BTreeMap<String, Value>,
    /// One row per combination of the requested dimensions; empty when no `dimensions` were given.
    #[serde(default)]
    pub data: Vec<Value>,
}

/// A segment to add contacts to.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentInput {
    /// Segment id (UUID).
    pub id: String,
}

/// A topic subscription to set on contacts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicSubscriptionInput {
    /// Topic id (UUID).
    pub id: String,
    /// `opt_in` or `opt_out`.
    pub subscription: String,
}

#[derive(Deserialize)]
struct ErrorBody {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    message: Option<String>,
    #[serde(default)]
    errors: Vec<ErrorItem>,
}

#[derive(Deserialize)]
struct ErrorItem {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    details: Option<String>,
}

pub(crate) fn url(client: &PauboxClient, segments: &[&str]) -> Result<Url, PauboxError> {
    if let Some(bad) = segments
        .iter()
        .find(|s| s.is_empty() || **s == "." || **s == "..")
    {
        return Err(PauboxError::Validation(format!(
            "path parameter must be a non-empty id, got {bad:?}"
        )));
    }
    let mut url = client.base_url.clone();
    url.path_segments_mut()
        .map_err(|_| PauboxError::Validation("base URL cannot have a path".into()))?
        .pop_if_empty()
        .extend(segments);
    Ok(url)
}

pub(crate) fn url_with_query<P: Serialize>(
    client: &PauboxClient,
    segments: &[&str],
    params: &P,
) -> Result<Url, PauboxError> {
    let mut url = url(client, segments)?;
    let pairs: Vec<(String, String)> = match serde_json::to_value(params)? {
        Value::Object(map) => map
            .into_iter()
            .filter_map(|(k, v)| query_value(v).map(|v| (k, v)))
            .collect(),
        _ => Vec::new(),
    };
    if !pairs.is_empty() {
        url.query_pairs_mut().extend_pairs(pairs);
    }
    Ok(url)
}

fn query_value(value: Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(s) => Some(s),
        Value::Array(items) if items.is_empty() => None,
        Value::Array(items) => Some(
            items
                .into_iter()
                .filter_map(query_value)
                .collect::<Vec<_>>()
                .join(","),
        ),
        other => Some(other.to_string()),
    }
}

pub(crate) async fn send<T: DeserializeOwned>(
    client: &PauboxClient,
    request: reqwest::RequestBuilder,
) -> Result<T, PauboxError> {
    let resp = request
        .header("Authorization", client.auth_header())
        .header("Accept", "application/json")
        .send()
        .await?;

    let status = resp.status();
    if status.is_success() {
        let text = resp.text().await?;
        return Ok(serde_json::from_str::<T>(&text)?);
    }

    let status = status.as_u16();
    let body = resp.text().await.unwrap_or_default();
    Err(error_for(status, body))
}

fn error_for(status: u16, body: String) -> PauboxError {
    let summary = serde_json::from_str::<ErrorBody>(&body)
        .ok()
        .and_then(|err| {
            let (name, message) = match (err.name, err.message) {
                (None, None) => err
                    .errors
                    .into_iter()
                    .next()
                    .map(|item| (item.title, item.details))?,
                pair => pair,
            };
            match (name, message) {
                (Some(name), Some(message)) => Some(format!("{name}: {message}")),
                (Some(only), None) | (None, Some(only)) => Some(only),
                (None, None) => None,
            }
        })
        .unwrap_or(body);

    if status == 401 {
        PauboxError::Auth(summary)
    } else {
        PauboxError::Http {
            status,
            body: summary,
        }
    }
}
