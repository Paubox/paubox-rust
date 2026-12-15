use serde::{Deserialize, Serialize};

use super::{send, url_with_query, List};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct AuditEntry {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub occurred_at: String,
    pub actor: AuditActor,
    pub action: String,
    pub resource: AuditResource,
    #[serde(default)]
    pub ip: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuditActor {
    #[serde(rename = "type")]
    pub actor_type: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuditResource {
    #[serde(rename = "type")]
    pub resource_type: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListAuditLogParams {
    pub actor_type: Option<String>,
    pub actor_id: Option<String>,
    pub action: Option<String>,
    pub resource_type: Option<String>,
    pub resource_id: Option<String>,
    pub resource_name: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

impl PauboxClient {
    pub async fn list_audit_log(
        &self,
        params: &ListAuditLogParams,
    ) -> Result<List<AuditEntry>, PauboxError> {
        let url = url_with_query(self, &["audit-log"], params)?;
        send(self, self.http.get(url)).await
    }
}
