use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{send, url, url_with_query, Deleted, List, ListParams};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A template as it appears in [`list_templates`](crate::PauboxClient::list_templates), without its content.
#[derive(Debug, Clone, Deserialize)]
pub struct TemplateSummary {
    /// Object type, always `template`.
    #[serde(default)]
    pub object: String,
    /// Template id (UUID).
    pub id: String,
    /// Template name.
    pub name: String,
    /// Optional alias the template can be addressed by instead of its id.
    #[serde(default)]
    pub alias: Option<String>,
    /// `draft` or `published`.
    pub status: String,
    /// Whether the draft differs from the published version.
    #[serde(default)]
    pub has_unpublished_changes: bool,
    /// Equal to `has_unpublished_changes`.
    #[serde(default)]
    pub has_unpublished_versions: bool,
    /// Number of the published version, if any.
    #[serde(default)]
    pub current_version: Option<i64>,
    /// The published version's id, which a send pins; `None` on a draft.
    #[serde(default)]
    pub current_version_id: Option<String>,
    /// Folder the template is in, if any.
    #[serde(default)]
    pub folder_id: Option<String>,
    /// When the template was last published (RFC 3339).
    #[serde(default)]
    pub published_at: Option<String>,
    /// When the template was created (RFC 3339).
    pub created_at: String,
    /// When the template was last updated (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// A template with its draft content.
#[derive(Debug, Clone, Deserialize)]
pub struct Template {
    /// Object type, always `template`.
    #[serde(default)]
    pub object: String,
    /// Template id (UUID).
    pub id: String,
    /// Template name.
    pub name: String,
    /// Optional alias the template can be addressed by instead of its id.
    #[serde(default)]
    pub alias: Option<String>,
    /// `draft` or `published`.
    pub status: String,
    /// Whether the draft differs from the published version.
    #[serde(default)]
    pub has_unpublished_changes: bool,
    /// Equal to `has_unpublished_changes`.
    #[serde(default)]
    pub has_unpublished_versions: bool,
    /// Number of the published version, if any.
    #[serde(default)]
    pub current_version: Option<i64>,
    /// The published version's id, which a send pins; `None` on a draft.
    #[serde(default)]
    pub current_version_id: Option<String>,
    /// Folder the template is in, if any.
    #[serde(default)]
    pub folder_id: Option<String>,
    /// Subject line.
    #[serde(default)]
    pub subject: Option<String>,
    /// Sender address.
    #[serde(default)]
    pub from: Option<String>,
    /// Reply-to address.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// HTML body.
    #[serde(default)]
    pub html: String,
    /// Plain-text body.
    #[serde(default)]
    pub text: Option<String>,
    /// Preview text shown by mail clients after the subject.
    #[serde(default)]
    pub preview_text: Option<String>,
    /// Editor document the HTML was built from, as free-form JSON.
    #[serde(default)]
    pub editor_json: Option<Value>,
    /// Variables the content uses.
    #[serde(default)]
    pub variables: Vec<TemplateVariable>,
    /// When the template was last published (RFC 3339).
    #[serde(default)]
    pub published_at: Option<String>,
    /// When the template was created (RFC 3339).
    pub created_at: String,
    /// When the template was last updated (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// A variable a template's content can reference.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TemplateVariable {
    /// Variable name.
    pub key: String,
    /// `string` (the default) or `number`; sent as `type`.
    #[serde(default, rename = "type", skip_serializing_if = "Option::is_none")]
    pub variable_type: Option<String>,
    /// Value used when a send supplies none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_value: Option<Value>,
}

/// Filters and paging for [`list_templates`](crate::PauboxClient::list_templates).
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListTemplatesParams {
    /// Only templates in this folder.
    pub folder_id: Option<String>,
    /// Page size, 1–100.
    pub limit: Option<u32>,
    /// Cursor: the last id of the previous page, for the next (older) page.
    pub after: Option<String>,
    /// Cursor: the first id of the current page, for the previous (newer) page.
    pub before: Option<String>,
}

/// Body for [`create_template`](crate::PauboxClient::create_template). `name` and `html` are required.
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateTemplate {
    /// Template name.
    pub name: String,
    /// HTML body.
    pub html: String,
    /// Alias the template can be addressed by instead of its id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// Subject line.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// Sender address.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Reply-to address (a single address).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<String>,
    /// Plain-text body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Preview text shown by mail clients after the subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<String>,
    /// Editor document the HTML was built from, as free-form JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_json: Option<Value>,
    /// Variables the content uses.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<TemplateVariable>>,
    /// Folder to put the template in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<String>,
}

/// Changes for [`update_template`](crate::PauboxClient::update_template), applied to the draft.
///
/// Every field is optional and `None` leaves it alone. For `Option<Option<T>>` fields `Some(None)` sends `null` to clear the field.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateTemplate {
    /// New template name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// New HTML body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub html: Option<String>,
    /// Alias; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<Option<String>>,
    /// Subject line; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<Option<String>>,
    /// Sender address; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<Option<String>>,
    /// Reply-to address; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reply_to: Option<Option<String>>,
    /// Plain-text body; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<Option<String>>,
    /// Preview text; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preview_text: Option<Option<String>>,
    /// Editor document; `Some(Value::Null)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_json: Option<Value>,
    /// Replacement list of variables.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Vec<TemplateVariable>>,
    /// Folder to move the template to; `Some(None)` removes it from its folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_id: Option<Option<String>>,
}

/// Body for [`render_template`](crate::PauboxClient::render_template).
#[derive(Debug, Clone, Default, Serialize)]
pub struct RenderTemplate {
    /// Variable values to render with, as a JSON object.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variables: Option<Value>,
    /// Which content to render: `published` (the default) or `draft`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// A template rendered with variables.
#[derive(Debug, Clone, Deserialize)]
pub struct RenderedTemplate {
    /// Object type, always `rendered_template`.
    #[serde(default)]
    pub object: String,
    /// Rendered subject line.
    #[serde(default)]
    pub subject: Option<String>,
    /// Rendered sender address.
    #[serde(default)]
    pub from: Option<String>,
    /// Rendered reply-to address.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// Rendered hTML body.
    #[serde(default)]
    pub html: String,
    /// Rendered plain-text body.
    #[serde(default)]
    pub text: Option<String>,
}

/// A published version as it appears in [`list_template_versions`](crate::PauboxClient::list_template_versions).
#[derive(Debug, Clone, Deserialize)]
pub struct TemplateVersionSummary {
    /// Object type, always `template_version`.
    #[serde(default)]
    pub object: String,
    /// Version id (UUID).
    pub id: String,
    /// Version number.
    pub version: i64,
    /// Subject line of this version.
    #[serde(default)]
    pub subject: Option<String>,
    /// `true` only for the template's live version. Every version is a published snapshot.
    #[serde(default)]
    pub published: bool,
    /// When the version was published (RFC 3339).
    pub created_at: String,
}

/// One published version of a template, with its content.
#[derive(Debug, Clone, Deserialize)]
pub struct TemplateVersion {
    /// Object type, always `template_version`.
    #[serde(default)]
    pub object: String,
    /// Version id (UUID).
    pub id: String,
    /// Version number.
    pub version: i64,
    /// Subject line of this version.
    #[serde(default)]
    pub subject: Option<String>,
    /// `true` only for the template's live version. Every version is a published snapshot.
    #[serde(default)]
    pub published: bool,
    /// Sender address.
    #[serde(default)]
    pub from: Option<String>,
    /// Reply-to address.
    #[serde(default)]
    pub reply_to: Option<String>,
    /// HTML body.
    #[serde(default)]
    pub html: String,
    /// Plain-text body.
    #[serde(default)]
    pub text: Option<String>,
    /// Preview text shown by mail clients after the subject.
    #[serde(default)]
    pub preview_text: Option<String>,
    /// Editor document the HTML was built from, as free-form JSON.
    #[serde(default)]
    pub editor_json: Option<Value>,
    /// Variables the content uses.
    #[serde(default)]
    pub variables: Vec<TemplateVariable>,
    /// When the version was published (RFC 3339).
    pub created_at: String,
}

/// A folder that groups templates.
#[derive(Debug, Clone, Deserialize)]
pub struct TemplateFolder {
    /// Object type, always `template_folder`.
    #[serde(default)]
    pub object: String,
    /// Folder id (UUID).
    pub id: String,
    /// Folder name.
    pub name: String,
    /// When the folder was created (RFC 3339).
    pub created_at: String,
    /// When the folder was last updated (RFC 3339).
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
    /// List templates, newest first (`GET /templates`).
    ///
    /// Templates, template folders and suppressions report authentication failures as 401 `{"errors": [{"code", "title", "details"}]}`; that maps to [`PauboxError::Auth`] carrying `"title: details"`.
    pub async fn list_templates(
        &self,
        params: &ListTemplatesParams,
    ) -> Result<List<TemplateSummary>, PauboxError> {
        let url = url_with_query(self, &["templates"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a template (`POST /templates`).
    ///
    /// Returns the whole created [`Template`].
    pub async fn create_template(
        &self,
        template: &CreateTemplate,
    ) -> Result<Template, PauboxError> {
        let url = url(self, &["templates"])?;
        send(self, self.http.post(url).json(template)).await
    }

    /// Retrieve a template by id or alias (`GET /templates/{template}`).
    pub async fn get_template(&self, id_or_alias: &str) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias])?;
        send(self, self.http.get(url)).await
    }

    /// Update a template's draft by id or alias (`PATCH /templates/{template}`).
    ///
    /// Returns the whole updated [`Template`]. Publish to make the changes live.
    pub async fn update_template(
        &self,
        id_or_alias: &str,
        changes: &UpdateTemplate,
    ) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Delete a template by id or alias (`DELETE /templates/{template}`).
    pub async fn delete_template(&self, id_or_alias: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["templates", id_or_alias])?;
        send(self, self.http.delete(url)).await
    }

    /// Publish the draft as a new version (`POST /templates/{template}/publish`).
    pub async fn publish_template(&self, id_or_alias: &str) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "publish"])?;
        send(self, self.http.post(url)).await
    }

    /// Copy a template into a new draft (`POST /templates/{template}/duplicate`).
    pub async fn duplicate_template(&self, id_or_alias: &str) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "duplicate"])?;
        send(self, self.http.post(url)).await
    }

    /// Render the published or draft content with variables (`POST /templates/{template}/render`).
    pub async fn render_template(
        &self,
        id_or_alias: &str,
        render: &RenderTemplate,
    ) -> Result<RenderedTemplate, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "render"])?;
        send(self, self.http.post(url).json(render)).await
    }

    /// Publish a copy of an earlier version and reset the draft to it (`POST /templates/{template}/revert`).
    pub async fn revert_template(
        &self,
        id_or_alias: &str,
        version_id: &str,
    ) -> Result<Template, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "revert"])?;
        let body = RevertTemplateRequest { version_id };
        send(self, self.http.post(url).json(&body)).await
    }

    /// List a template's published versions (`GET /templates/{template}/versions`).
    pub async fn list_template_versions(
        &self,
        id_or_alias: &str,
        params: &ListParams,
    ) -> Result<List<TemplateVersionSummary>, PauboxError> {
        let url = url_with_query(self, &["templates", id_or_alias, "versions"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Retrieve one published version (`GET /templates/{template}/versions/{version_id}`).
    pub async fn get_template_version(
        &self,
        id_or_alias: &str,
        version_id: &str,
    ) -> Result<TemplateVersion, PauboxError> {
        let url = url(self, &["templates", id_or_alias, "versions", version_id])?;
        send(self, self.http.get(url)).await
    }

    /// List template folders (`GET /template-folders`).
    pub async fn list_template_folders(
        &self,
        params: &ListParams,
    ) -> Result<List<TemplateFolder>, PauboxError> {
        let url = url_with_query(self, &["template-folders"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a template folder (`POST /template-folders`).
    ///
    /// Returns the whole created [`TemplateFolder`].
    pub async fn create_template_folder(&self, name: &str) -> Result<TemplateFolder, PauboxError> {
        let url = url(self, &["template-folders"])?;
        let body = TemplateFolderRequest { name };
        send(self, self.http.post(url).json(&body)).await
    }

    /// Retrieve a template folder (`GET /template-folders/{id}`).
    pub async fn get_template_folder(&self, id: &str) -> Result<TemplateFolder, PauboxError> {
        let url = url(self, &["template-folders", id])?;
        send(self, self.http.get(url)).await
    }

    /// Rename a template folder (`PATCH /template-folders/{id}`).
    pub async fn update_template_folder(
        &self,
        id: &str,
        name: &str,
    ) -> Result<TemplateFolder, PauboxError> {
        let url = url(self, &["template-folders", id])?;
        let body = TemplateFolderRequest { name };
        send(self, self.http.patch(url).json(&body)).await
    }

    /// Delete a template folder (`DELETE /template-folders/{id}`).
    pub async fn delete_template_folder(&self, id: &str) -> Result<Deleted, PauboxError> {
        let url = url(self, &["template-folders", id])?;
        send(self, self.http.delete(url)).await
    }
}
