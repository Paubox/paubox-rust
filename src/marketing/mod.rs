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

#[derive(Debug, Clone, Deserialize)]
pub struct List<T> {
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub has_more: bool,
    #[serde(default = "Vec::new")]
    pub data: Vec<T>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ObjectRef {
    #[serde(default)]
    pub object: String,
    pub id: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Deleted {
    #[serde(default)]
    pub object: String,
    pub id: String,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListParams {
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Metrics {
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub start_date: Option<String>,
    #[serde(default)]
    pub end_date: Option<String>,
    #[serde(default)]
    pub granularity: Option<String>,
    #[serde(default)]
    pub metrics: Vec<String>,
    #[serde(default)]
    pub dimensions: Vec<String>,
    #[serde(default)]
    pub totals: BTreeMap<String, Value>,
    #[serde(default)]
    pub data: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentInput {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicSubscriptionInput {
    pub id: String,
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
