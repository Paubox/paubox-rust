use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, Metrics, ObjectRef};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct AutomationSummary {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    pub status: String,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Automation {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    pub status: String,
    #[serde(default)]
    pub version: i64,
    #[serde(default)]
    pub steps: Vec<Value>,
    #[serde(default)]
    pub connections: Vec<Value>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListAutomationsParams {
    pub status: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateAutomation {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateAutomation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connections: Option<Vec<Value>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct AutomationMetricsParams {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub timezone: Option<String>,
    pub granularity: Option<String>,
    pub metrics: Vec<String>,
    pub dimensions: Vec<String>,
    pub automation_id: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StopAutomation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_runs: Option<bool>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutomationStatusResult {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub status: String,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListAutomationRunsParams {
    pub status: Vec<String>,
    pub contact_id: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutomationRunSummary {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub contact_id: Option<String>,
    #[serde(default)]
    pub automation_version: i64,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutomationRun {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub status: String,
    #[serde(default)]
    pub contact_id: Option<String>,
    #[serde(default)]
    pub automation_version: i64,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub steps: Vec<AutomationRunStep>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AutomationRunStep {
    pub key: String,
    #[serde(rename = "type")]
    pub step_type: String,
    pub status: String,
    #[serde(default)]
    pub started_at: Option<String>,
    #[serde(default)]
    pub completed_at: Option<String>,
    #[serde(default)]
    pub output: Option<Value>,
    #[serde(default)]
    pub error: Option<String>,
    pub created_at: String,
}

impl PauboxClient {
    pub async fn list_automations(
        &self,
        params: &ListAutomationsParams,
    ) -> Result<List<AutomationSummary>, PauboxError> {
        let url = url_with_query(self, &["automations"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_automation(
        &self,
        automation: &CreateAutomation,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["automations"])?;
        send(self, self.http.post(url).json(automation)).await
    }

    pub async fn get_automation_metrics(
        &self,
        params: &AutomationMetricsParams,
    ) -> Result<Metrics, PauboxError> {
        let url = url_with_query(self, &["automations", "metrics"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn get_automation(&self, id: &str) -> Result<Automation, PauboxError> {
        let url = url(self, &["automations", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_automation(
        &self,
        id: &str,
        changes: &UpdateAutomation,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["automations", id])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_automation(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["automations", id])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn duplicate_automation(&self, id: &str) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["automations", id, "duplicate"])?;
        send(self, self.http.post(url)).await
    }

    pub async fn stop_automation(
        &self,
        id: &str,
        options: &StopAutomation,
    ) -> Result<AutomationStatusResult, PauboxError> {
        let url = url(self, &["automations", id, "stop"])?;
        send(self, self.http.post(url).json(options)).await
    }

    pub async fn list_automation_runs(
        &self,
        id: &str,
        params: &ListAutomationRunsParams,
    ) -> Result<List<AutomationRunSummary>, PauboxError> {
        let url = url_with_query(self, &["automations", id, "runs"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn get_automation_run(
        &self,
        id: &str,
        run_id: &str,
    ) -> Result<AutomationRun, PauboxError> {
        let url = url(self, &["automations", id, "runs", run_id])?;
        send(self, self.http.get(url)).await
    }
}
