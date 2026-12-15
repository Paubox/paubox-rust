use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, Deleted, List, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct Suppression {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub email: String,
    pub origin: String,
    pub reason: String,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub source_id: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListSuppressionsParams {
    pub origin: Option<String>,
    pub reason: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateSuppression {
    pub email: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemoveSuppressions {
    Emails(Vec<String>),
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
    pub async fn list_suppressions(
        &self,
        params: &ListSuppressionsParams,
    ) -> Result<List<Suppression>, PauboxError> {
        let url = url_with_query(self, &["suppressions"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_suppression(
        &self,
        suppression: &CreateSuppression,
    ) -> Result<Suppression, PauboxError> {
        let url = url(self, &["suppressions"])?;
        send(self, self.http.post(url).json(suppression)).await
    }

    pub async fn get_suppression(&self, id_or_email: &str) -> Result<Suppression, PauboxError> {
        let url = url(self, &["suppressions", id_or_email])?;
        send(self, self.http.get(url)).await
    }

    pub async fn delete_suppression(&self, id_or_email: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["suppressions", id_or_email])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn add_suppressions(&self, emails: &[&str]) -> Result<Vec<ObjectRef>, PauboxError> {
        let url = url(self, &["suppressions", "batch", "add"])?;
        let body = AddSuppressionsRequest { emails };
        let wrapper: DataWrapper<Vec<ObjectRef>> =
            send(self, self.http.post(url).json(&body)).await?;
        Ok(wrapper.data)
    }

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
