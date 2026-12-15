use serde::{Deserialize, Serialize};

use super::{send, url};
use crate::client::PauboxClient;
use crate::error::PauboxError;

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub object: String,
    pub business: BusinessSettings,
    pub sending: SendingSettings,
    pub unsubscribe_page: UnsubscribePageSettings,
    pub auto_pause: AutoPauseSettings,
    #[serde(default)]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BusinessSettings {
    #[serde(default)]
    pub company_name: Option<String>,
    #[serde(default)]
    pub physical_address: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SendingSettings {
    #[serde(default)]
    pub default_from: Option<String>,
    #[serde(default)]
    pub default_reply_to: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct UnsubscribePageSettings {
    #[serde(default)]
    pub logo_url: Option<String>,
    #[serde(default)]
    pub primary_color: Option<String>,
    #[serde(default)]
    pub text_color: Option<String>,
    #[serde(default)]
    pub background_color: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AutoPauseSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub bounce_rate: Option<f64>,
    #[serde(default)]
    pub complaint_rate: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business: Option<UpdateBusinessSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sending: Option<UpdateSendingSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribe_page: Option<UpdateUnsubscribePageSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_pause: Option<UpdateAutoPauseSettings>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateBusinessSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company_name: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub physical_address: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateSendingSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_from: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_reply_to: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateUnsubscribePageSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub primary_color: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_color: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<Option<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<Option<String>>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateAutoPauseSettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounce_rate: Option<Option<f64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub complaint_rate: Option<Option<f64>>,
}

impl PauboxClient {
    pub async fn get_settings(&self) -> Result<Settings, PauboxError> {
        let url = url(self, &["settings"])?;
        send(self, self.http.get(url)).await
    }

    pub async fn update_settings(&self, changes: &UpdateSettings) -> Result<Settings, PauboxError> {
        let url = url(self, &["settings"])?;
        send(self, self.http.patch(url).json(changes)).await
    }
}
