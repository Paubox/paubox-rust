use serde::{Deserialize, Serialize};

use super::{send, url_with_query, List};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// One audit log entry. Append-only; never holds message content or contact fields.
#[derive(Debug, Clone, Deserialize)]
pub struct AuditEntry {
    /// Object type, always `audit_entry`.
    #[serde(default)]
    pub object: String,
    /// Entry id.
    pub id: String,
    /// When the change was made (RFC 3339).
    pub occurred_at: String,
    /// Who made the change.
    pub actor: AuditActor,
    /// What happened, as `<resource>.<past tense>`, for example `broadcast.sent`.
    pub action: String,
    /// What was changed.
    pub resource: AuditResource,
    /// The caller's IP address, when known.
    #[serde(default)]
    pub ip: Option<String>,
    /// The caller's `User-Agent`, when sent.
    #[serde(default)]
    pub user_agent: Option<String>,
}

/// The actor of an [`AuditEntry`].
#[derive(Debug, Clone, Deserialize)]
pub struct AuditActor {
    /// `user` (a dashboard user), `api_key` (an Email API key) or `system` (a background worker).
    #[serde(rename = "type")]
    pub actor_type: String,
    /// The Email API key id for `api_key`, the IAM user id for `user`; `None` for `system`.
    #[serde(default)]
    pub id: Option<String>,
    /// The user's name, for `user`; `None` otherwise.
    #[serde(default)]
    pub name: Option<String>,
}

/// The resource an [`AuditEntry`] refers to.
#[derive(Debug, Clone, Deserialize)]
pub struct AuditResource {
    /// Resource type, for example `broadcast`, `contact`, `segment` or `settings`.
    #[serde(rename = "type")]
    pub resource_type: String,
    /// Resource id; `None` for `settings`.
    #[serde(default)]
    pub id: Option<String>,
    /// The resource's name when the entry was written.
    #[serde(default)]
    pub name: Option<String>,
}

/// Filters and paging for [`PauboxClient::list_audit_log`]. Filters match exactly and combine with AND.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListAuditLogParams {
    /// Only entries by this actor type: `user`, `api_key` or `system`.
    pub actor_type: Option<String>,
    /// Only entries by this actor id; pair it with `actor_type`.
    pub actor_id: Option<String>,
    /// Only entries with this action, for example `broadcast.sent`.
    pub action: Option<String>,
    /// Only entries for this resource type.
    pub resource_type: Option<String>,
    /// Only entries for this resource id.
    pub resource_id: Option<String>,
    /// Part of the resource's name, matched case-insensitively.
    pub resource_name: Option<String>,
    /// Inclusive start: an RFC 3339 timestamp or a `YYYY-MM-DD` date (UTC).
    pub start_date: Option<String>,
    /// End: an RFC 3339 timestamp (exclusive) or a `YYYY-MM-DD` date that includes the whole day (UTC).
    pub end_date: Option<String>,
    /// Page size, 1–100.
    pub limit: Option<u32>,
    /// Cursor: the last id of the previous page, to fetch the next (older) page.
    pub after: Option<String>,
    /// Cursor: the first id of the current page, to fetch the previous (newer) page.
    pub before: Option<String>,
}

impl PauboxClient {
    /// List audit log entries, newest first (`GET /audit-log`).
    pub async fn list_audit_log(
        &self,
        params: &ListAuditLogParams,
    ) -> Result<List<AuditEntry>, PauboxError> {
        let url = url_with_query(self, &["audit-log"], params)?;
        send(self, self.http.get(url)).await
    }
}
