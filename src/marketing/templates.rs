use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ListParams};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct TemplateSummary {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub alias: Option<String>,
    pub status: String,
    #[serde(default)]
    pub has_unpublished_changes: bool,
    #[serde(default)]
    pub has_unpublished_versions: bool,
    #[serde(default)]
    pub current_version: Option<i64>,
    #[serde(default)]
    pub current_version_id: Option<String>,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub published_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Template {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub alias: Option<String>,
    pub status: String,
    #[serde(default)]
    pub has_unpublished_changes: bool,
    #[serde(default)]
    pub has_unpublished_versions: bool,
    #[serde(default)]
    pub current_version: Option<i64>,
    #[serde(default)]
    pub current_version_id: Option<String>,
    #[serde(default)]
    pub folder_id: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub html: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub preview_text: Option<String>,
    #[serde(default)]
    pub editor_json: Option<Value>,
    #[serde(default)]
    pub variables: Vec<TemplateVariable>,
    #[serde(default)]
    pub published_at: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateVariable {
    pub key: String,
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub variable_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_value: Option<Value>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct ListTemplatesParams {
    pub folder_id: Option<String>,
    pub limit: Option<u32>,
    pub after: Option<String>,
    pub before: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateTemplate {
    pub name: String,
    pub html: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_json: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<TemplateVariable>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateTemplate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_json: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<TemplateVariable>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RenderTemplate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RenderedTemplate {
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub html: String,
    #[serde(default)]
    pub text: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TemplateVersionSummary {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub version: i64,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub published: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TemplateVersion {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub version: i64,
    #[serde(default)]
    pub subject: Option<String>,
    #[serde(default)]
    pub published: bool,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub html: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub preview_text: Option<String>,
    #[serde(default)]
    pub editor_json: Option<Value>,
    #[serde(default)]
    pub variables: Vec<TemplateVariable>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TemplateFolder {
    #[serde(default)]
    pub object: String,
    pub id: String,
    pub name: String,
    pub created_at: String,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Serialize)]
struct RevertTemplateRequest<'a> {
    version_id: &'a str,
}

#[derive(Serialize)]
struct TemplateFolderRequest<'a> {
    name: &'a str,
}

impl PauboxClient {
    pub async fn list_templates(
        &self,
        params: &ListTemplatesParams,
    ) -> Result<List<TemplateSummary>, PauboxError> {
        let url = url_with_query(self, &["templates"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_template(
        &self,
        template: &CreateTemplate,
    ) -> Result<Template, PauboxError> {
        let url = url(self, &["templates"])?;
        send(self, self.http.post(url).json(template)).await
    }

    pub async fn get_template(&self, id_or_alias: &str) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_template(
        &self,
        id_or_alias: &str,
        changes: &UpdateTemplate,
    ) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    pub async fn delete_template(&self, id_or_alias: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["templates", id_or_alias])?;
        send(self, self.http.delete(url)).await
    }

    pub async fn publish_template(&self, id_or_alias: &str) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "publish"])?;
        send(self, self.http.post(url)).await
    }

    pub async fn duplicate_template(&self, id_or_alias: &str) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "duplicate"])?;
        send(self, self.http.post(url)).await
    }

    pub async fn render_template(
        &self,
        id_or_alias: &str,
        render: &RenderTemplate,
    ) -> Result<RenderedTemplate, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "render"])?;
        send(self, self.http.post(url).json(render)).await
    }

    pub async fn revert_template(
        &self,
        id_or_alias: &str,
        version_id: &str,
    ) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "revert"])?;
        let body = RevertTemplateRequest { version_id };
        send(self, self.http.post(url).json(&body)).await
    }

    pub async fn list_template_versions(
        &self,
        id_or_alias: &str,
        params: &ListParams,
    ) -> Result<List<TemplateVersionSummary>, PauboxError> {
        let url = url_with_query(self, &["templates", id_or_alias, "versions"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn get_template_version(
        &self,
        id_or_alias: &str,
        version_id: &str,
    ) -> Result<TemplateVersion, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "versions", version_id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn list_template_folders(
        &self,
        params: &ListParams,
    ) -> Result<List<TemplateFolder>, PauboxError> {
        let url = url_with_query(self, &["template-folders"], params)?;
        send(self, self.http.get(url)).await
    }

    pub async fn create_template_folder(&self, name: &str) -> Result<TemplateFolder, PauboxError> {
        let url = url(self, &["template-folders"])?;
        let body = TemplateFolderRequest { name };
        send(self, self.http.post(url).json(&body)).await
    }

    pub async fn get_template_folder(&self, id: &str) -> Result<TemplateFolder, PauboxError> {
        let url = url(self, &["template-folders", id])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_template_folder(
        &self,
        id: &str,
        name: &str,
    ) -> Result<TemplateFolder, PauboxError> {
        let url = url(self, &["template-folders", id])?;
        let body = TemplateFolderRequest { name };
        send(self, self.http.patch(url).json(&body)).await
    }

    pub async fn delete_template_folder(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["template-folders", id])?;
        send(self, self.http.delete(url)).await
    }
}
