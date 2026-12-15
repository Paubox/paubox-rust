use serde::{Deserialize, Serialize};

use super::{send, url, url_with_query, Deleted, List, ListParams, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct Topic {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub default_subscription: String,
    pub visibility: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateTopic {
    pub name: String,
    pub default_subscription: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateTopic {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

impl PauboxClient {
    pub async fn list_topics(&self, params: &ListParams) -> Result<List<Topic>, PauboxError> {
        let url = url_with_query(self, &["topics"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_topic(&self, topic: &CreateTopic) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["topics"])?;
        send(self, self.http.post(url).json(topic)).await
    }

    pub async fn get_topic(&self, id: &str) -> Result<Topic, PauboxError> {
        let url = url(self, &["topics", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_topic(
        &self,
        id: &str,
        changes: &UpdateTopic,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["topics", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_topic(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["topics", id])?;
        send(self, self.http.delete(url)).await
    }
}
