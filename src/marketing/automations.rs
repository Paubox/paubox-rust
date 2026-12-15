use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, Metrics, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// An automation as it appears in a list, without its step graph.
#[derive(Debug, Clone, Deserialize)]
pub struct AutomationSummary {
    /// Object type, always `automation`.
    #[serde(default)]
    pub object: String,
    /// Automation id (UUID).
    pub id: String,
    /// Automation name.
    pub name: String,
    /// `enabled`, `disabled`, or `draining` (stopped, with open runs finishing).
    pub status: String,
    /// When the automation was created (RFC 3339).
    pub created_at: String,
    /// When the automation was last updated (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// An automation with its graph of keyed steps and connections.
#[derive(Debug, Clone, Deserialize)]
pub struct Automation {
    /// Object type, always `automation`.
    #[serde(default)]
    pub object: String,
    /// Automation id (UUID).
    pub id: String,
    /// Automation name.
    pub name: String,
    /// `enabled`, `disabled`, or `draining` (stopped, with open runs finishing).
    pub status: String,
    /// Graph version: 1 on create, incremented by each update that sends `steps` and `connections`.
    #[serde(default)]
    pub version: i64,
    /// The automation's steps, as the JSON objects in the API reference.
    #[serde(default)]
    pub steps: Vec<Value>,
    /// Connections between steps, as the JSON objects in the API reference.
    #[serde(default)]
    pub connections: Vec<Value>,
    /// When the automation was created (RFC 3339).
    pub created_at: String,
    /// When the automation was last updated (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Filters and paging for [`PauboxClient::list_automations`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListAutomationsParams {
    /// Only automations with this status.
    pub status: Option<String>,
    /// Items per page, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Id of the last item on the previous page; not with `before`.
    pub after: Option<String>,
    /// Id of the first item on the next page; not with `after`.
    pub before: Option<String>,
}

/// Body for [`PauboxClient::create_automation`].
///
/// The automation is always created `disabled`; enable it with
/// [`PauboxClient::update_automation`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateAutomation {
    /// Automation name (trimmed).
    pub name: String,
    /// Optional, and only `disabled`; `enabled` is rejected with 422.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// The automation's steps, as JSON objects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Value>>,
    /// Connections between steps, as JSON objects.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<Value>>,
}

/// Changes for [`PauboxClient::update_automation`]. Only fields set are sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateAutomation {
    /// New name (trimmed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `enabled` or `disabled`; disabling an automation with open runs moves it to `draining`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Replacement steps. The graph can only change while the automation is `disabled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Value>>,
    /// Replacement connections. The graph can only change while the automation is `disabled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<Value>>,
}

/// Query for [`PauboxClient::get_automation_metrics`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AutomationMetricsParams {
    /// Start of the range: `YYYY-MM-DD` or RFC 3339. Defaults to 6 days before `end_date`.
    pub start_date: Option<String>,
    /// End of the range: `YYYY-MM-DD` or RFC 3339. Defaults to now.
    pub end_date: Option<String>,
    /// IANA time zone name for date-only bounds and period boundaries.
    pub timezone: Option<String>,
    /// `hourly`, `daily`, `weekly` or `monthly` (default `daily`).
    pub granularity: Option<String>,
    /// Metrics to return, e.g. `runs_started`, `runs_completed`, `avg_step_seconds`.
    pub metrics: Vec<String>,
    /// Any of `period`, `automation`, `step`; each adds its field to every `data` row.
    pub dimensions: Vec<String>,
    /// Restrict to these automations (up to 100).
    pub automation_id: Vec<String>,
}

/// Options for [`PauboxClient::stop_automation`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct StopAutomation {
    /// Cancel every open run instead of letting them finish. Mail already handed to the Email API may still go.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_runs: Option<bool>,
}

/// An automation's status after it was stopped.
#[derive(Debug, Clone, Deserialize)]
pub struct AutomationStatusResult {
    /// Object type, always `automation`.
    #[serde(default)]
    pub object: String,
    /// Automation id (UUID).
    pub id: String,
    /// `enabled`, `disabled`, or `draining`.
    pub status: String,
}

/// Filters and paging for [`PauboxClient::list_automation_runs`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListAutomationRunsParams {
    /// Only runs with any of these statuses: `running`, `completed`, `failed`, `canceled`.
    pub status: Vec<String>,
    /// Only this contact's runs.
    pub contact_id: Option<String>,
    /// Items per page, 1–100 (default 20).
    pub limit: Option<u32>,
    /// Id of the last item on the previous page; not with `before`.
    pub after: Option<String>,
    /// Id of the first item on the next page; not with `after`.
    pub before: Option<String>,
}

/// One run of an automation for a contact, as it appears in a list.
#[derive(Debug, Clone, Deserialize)]
pub struct AutomationRunSummary {
    /// Object type, always `automation_run`.
    #[serde(default)]
    pub object: String,
    /// Run id (UUID).
    pub id: String,
    /// `running`, `completed`, `failed` or `canceled`.
    pub status: String,
    /// The contact the run is for; `None` once the contact is erased.
    #[serde(default)]
    pub contact_id: Option<String>,
    /// The automation version the run started on.
    #[serde(default)]
    pub automation_version: i64,
    /// When the trigger step ran (RFC 3339); `None` until then.
    #[serde(default)]
    pub started_at: Option<String>,
    /// When the run ended (RFC 3339).
    #[serde(default)]
    pub completed_at: Option<String>,
    /// When the run was created (RFC 3339).
    pub created_at: String,
}

/// One run of an automation, with its per-step history.
#[derive(Debug, Clone, Deserialize)]
pub struct AutomationRun {
    /// Object type, always `automation_run`.
    #[serde(default)]
    pub object: String,
    /// Run id (UUID).
    pub id: String,
    /// `running`, `completed`, `failed` or `canceled`.
    pub status: String,
    /// The contact the run is for; `None` once the contact is erased.
    #[serde(default)]
    pub contact_id: Option<String>,
    /// The automation version the run started on.
    #[serde(default)]
    pub automation_version: i64,
    /// When the trigger step ran (RFC 3339); `None` until then.
    #[serde(default)]
    pub started_at: Option<String>,
    /// When the run ended (RFC 3339).
    #[serde(default)]
    pub completed_at: Option<String>,
    /// When the run was created (RFC 3339).
    pub created_at: String,
    /// History of each step in the run.
    #[serde(default)]
    pub steps: Vec<AutomationRunStep>,
}

/// One step's state within an automation run.
#[derive(Debug, Clone, Deserialize)]
pub struct AutomationRunStep {
    /// The step's key in the automation graph.
    pub key: String,
    /// Step type (the API's `type`).
    #[serde(rename = "type")]
    pub step_type: String,
    /// `pending`, `running`, `waiting`, `completed`, `failed`, `skipped` or `canceled`.
    pub status: String,
    /// When the step started (RFC 3339).
    #[serde(default)]
    pub started_at: Option<String>,
    /// When the step ended (RFC 3339).
    #[serde(default)]
    pub completed_at: Option<String>,
    /// Step output: the connection taken for `condition` and `wait_for_event`, `{email_id, template}` for `send_email`, otherwise `None`.
    #[serde(default)]
    pub output: Option<Value>,
    /// Why the step failed; `None` unless `failed`.
    #[serde(default)]
    pub error: Option<String>,
    /// When the step record was created (RFC 3339).
    pub created_at: String,
}

impl PauboxClient {
    /// List automations, newest first (`GET /automations`).
    pub async fn list_automations(
        &self,
        params: &ListAutomationsParams,
    ) -> Result<List<AutomationSummary>, PauboxError> {
        let url = url_with_query(self, &["automations"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create an automation (`POST /automations`). It is always created `disabled`.
    pub async fn create_automation(
        &self,
        automation: &CreateAutomation,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["automations"])?;
        send(self, self.http.post(url).json(automation)).await
    }

    /// Get automation metrics (`GET /automations/metrics`).
    pub async fn get_automation_metrics(
        &self,
        params: &AutomationMetricsParams,
    ) -> Result<Metrics, PauboxError> {
        let url = url_with_query(self, &["automations", "metrics"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Get an automation with its step graph (`GET /automations/{id}`).
    pub async fn get_automation(&self, id: &str) -> Result<Automation, PauboxError> {
        let url = url(self, &["automations", id])?;
        send(self, self.http.get(url)).await
    }

    /// Update an automation (`PATCH /automations/{id}`).
    ///
    /// Enable or disable it through `status`.
    pub async fn update_automation(
        &self,
        id: &str,
        changes: &UpdateAutomation,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["automations", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete an automation and its runs (`DELETE /automations/{id}`).
    ///
    /// Returns 409 unless the automation is `disabled`.
    pub async fn delete_automation(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["automations", id])?;
        send(self, self.http.delete(url)).await
    }

    /// Duplicate an automation as a `disabled` copy at version 1 (`POST /automations/{id}/duplicate`).
    pub async fn duplicate_automation(&self, id: &str) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["automations", id, "duplicate"])?;
        send(self, self.http.post(url)).await
    }

    /// Stop an automation so no new runs start (`POST /automations/{id}/stop`).
    ///
    /// Open runs finish while it is `draining`, unless `cancel_runs` is set.
    pub async fn stop_automation(
        &self,
        id: &str,
        options: &StopAutomation,
    ) -> Result<AutomationStatusResult, PauboxError> {
        let url = url(self, &["automations", id, "stop"])?;
        send(self, self.http.post(url).json(options)).await
    }

    /// List an automation's runs, newest first (`GET /automations/{id}/runs`).
    pub async fn list_automation_runs(
        &self,
        id: &str,
        params: &ListAutomationRunsParams,
    ) -> Result<List<AutomationRunSummary>, PauboxError> {
        let url = url_with_query(self, &["automations", id, "runs"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Get one run with its step history (`GET /automations/{id}/runs/{run_id}`).
    pub async fn get_automation_run(
        &self,
        id: &str,
        run_id: &str,
    ) -> Result<AutomationRun, PauboxError> {
        let url = url(self, &["automations", id, "runs", run_id])?;
        send(self, self.http.get(url)).await
    }
}
