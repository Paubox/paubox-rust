use serde::{Deserialize, Serialize};

use super::{send, url};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// Account-wide marketing settings. Every field is present, `None` when unset.
#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    /// Object type, always `settings`.
    #[serde(default)]
    pub object: String,
    /// Business details (deprecated; read and written through the default brand).
    pub business: BusinessSettings,
    /// Sending defaults (deprecated; read and written through the default brand).
    pub sending: SendingSettings,
    /// Branding for the unsubscribe and preferences pages.
    pub unsubscribe_page: UnsubscribePageSettings,
    /// Thresholds that stop a queued broadcast when its bounce or complaint rate crosses them.
    pub auto_pause: AutoPauseSettings,
    /// When settings were last saved (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Business details used in email footers.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct BusinessSettings {
    /// Fills `{{company_name}}`; prints empty when unset.
    #[serde(default)]
    pub company_name: Option<String>,
    /// Fills `{{physical_address}}`. Required to send or schedule a broadcast or enable an automation.
    #[serde(default)]
    pub physical_address: Option<String>,
}

/// Default sender addresses.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct SendingSettings {
    /// Suggested `from` address.
    #[serde(default)]
    pub default_from: Option<String>,
    /// Suggested `reply_to` address.
    #[serde(default)]
    pub default_reply_to: Option<String>,
}

/// Branding for the unsubscribe and preferences pages.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct UnsubscribePageSettings {
    /// Public address of the uploaded logo. Read-only.
    #[serde(default)]
    pub logo_url: Option<String>,
    /// Accent color for buttons and links.
    #[serde(default)]
    pub primary_color: Option<String>,
    /// Page text color.
    #[serde(default)]
    pub text_color: Option<String>,
    /// Page background color.
    #[serde(default)]
    pub background_color: Option<String>,
    /// Page title.
    #[serde(default)]
    pub title: Option<String>,
    /// Page description.
    #[serde(default)]
    pub description: Option<String>,
}

/// Auto-pause thresholds, as percentages of a broadcast's emails sent.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct AutoPauseSettings {
    /// Whether auto-pause is on.
    #[serde(default)]
    pub enabled: bool,
    /// Bounce rate percentage; `None` turns this check off.
    #[serde(default)]
    pub bounce_rate: Option<f64>,
    /// Complaint rate percentage; `None` turns this check off.
    #[serde(default)]
    pub complaint_rate: Option<f64>,
}

/// Changes for [`PauboxClient::update_settings`].
///
/// Within a section, an omitted field is unchanged and `Some(None)` sends `null` to clear it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSettings {
    /// Business detail changes (deprecated; use brands).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business: Option<UpdateBusinessSettings>,
    /// Sending default changes (deprecated; use brands).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sending: Option<UpdateSendingSettings>,
    /// Unsubscribe page branding changes. The logo cannot be set here.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribe_page: Option<UpdateUnsubscribePageSettings>,
    /// Auto-pause threshold changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_pause: Option<UpdateAutoPauseSettings>,
}

/// Business detail changes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateBusinessSettings {
    /// New company name; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<Option<String>>,
    /// New physical address; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physical_address: Option<Option<String>>,
}

/// Sending default changes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSendingSettings {
    /// New default `from` (must contain `@`); `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_from: Option<Option<String>>,
    /// New default `reply_to` (must contain `@`); `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reply_to: Option<Option<String>>,
}

/// Unsubscribe page branding changes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateUnsubscribePageSettings {
    /// New accent color; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_color: Option<Option<String>>,
    /// New text color; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<Option<String>>,
    /// New background color; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<Option<String>>,
    /// New page title; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<Option<String>>,
    /// New page description; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
}

/// Auto-pause threshold changes.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateAutoPauseSettings {
    /// Turn auto-pause on or off (cannot be cleared).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// New bounce rate percentage; `Some(None)` turns this check off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounce_rate: Option<Option<f64>>,
    /// New complaint rate percentage; `Some(None)` turns this check off.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complaint_rate: Option<Option<f64>>,
}

impl PauboxClient {
    /// Get account settings (`GET /settings`). Never 404; an account that never saved settings gets the defaults.
    pub async fn get_settings(&self) -> Result<Settings, PauboxError> {
        let url = url(self, &["settings"])?;
        send(self, self.http.get(url)).await
    }

    /// Update account settings (`PATCH /settings`) and return the result.
    pub async fn update_settings(&self, changes: &UpdateSettings) -> Result<Settings, PauboxError> {
        let url = url(self, &["settings"])?;
        send(self, self.http.patch(url).json(changes)).await
    }
}
