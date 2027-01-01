//! Paubox Forms API — retrieve form definitions and submit responses.
//!
//! The Forms API endpoints are **public** and are intended to be called on
//! behalf of form respondents. The one exception is submitting to a form that
//! requires hCaptcha, which needs [`FormsClient::with_api_key`].
//!
//! # Example
//! ```no_run
//! use paubox::forms::{FormsClient, FormSubmission};
//! use serde_json::json;
//!
//! # #[tokio::main]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let client = FormsClient::new();
//!
//! // Retrieve a form definition
//! let form = client.get_form("550e8400-e29b-41d4-a716-446655440000").await?;
//! println!("Form title: {}", form.title);
//!
//! // Submit a response
//! let submission = FormSubmission::builder()
//!     .form_data(json!({"first_name": "Jane", "last_name": "Doe"}))
//!     .build()?;
//! client.submit_form("550e8400-e29b-41d4-a716-446655440000", &submission).await?;
//! # Ok(())
//! # }
//! ```

pub mod form;
pub mod submission;

pub use form::Form;
pub use submission::{FormAttachment, FormSubmission, FormSubmissionBuilder};

use url::Url;

use crate::client::{ensure_trailing_slash, FORMS_BASE_URL};
use crate::error::PauboxError;

/// Client for the Paubox Forms API.
///
/// The Forms API does not require authentication, except to submit to a form
/// that requires hCaptcha (see [`FormsClient::with_api_key`]).  Create a standalone
/// instance with [`FormsClient::new`], or obtain one from an existing
/// [`crate::PauboxClient`] via [`crate::PauboxClient::forms`] (which reuses
/// the underlying connection pool).
#[derive(Clone)]
pub struct FormsClient {
    http: reqwest::Client,
    base_url: Url,
    api_key: Option<String>,
}

/// Leaves the API key out.
impl std::fmt::Debug for FormsClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FormsClient")
            .field("base_url", &self.base_url)
            .field("has_api_key", &self.api_key.is_some())
            .finish_non_exhaustive()
    }
}

impl FormsClient {
    /// Create a new `FormsClient` using the default Forms API base URL.
    pub fn new() -> Self {
        Self::with_http(reqwest::Client::new())
    }

    /// Create a `FormsClient` with a custom base URL.
    ///
    /// Primarily useful for tests that point at a mock server.
    pub fn with_base_url(mut base_url: Url) -> Self {
        ensure_trailing_slash(&mut base_url);
        Self {
            http: reqwest::Client::new(),
            base_url,
            api_key: None,
        }
    }

    /// Set an API key with the `forms` scope, for submitting to forms that
    /// require hCaptcha. The key has to be able to access the form, and is sent
    /// only when the form asks for it. A blank key is ignored.
    ///
    /// # Example
    /// ```no_run
    /// use paubox::forms::FormsClient;
    ///
    /// let client = FormsClient::new().with_api_key("YOUR_API_KEY");
    /// ```
    pub fn with_api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into()).filter(|key| !key.trim().is_empty());
        self
    }

    /// Create a `FormsClient` that reuses an existing `reqwest::Client`.
    ///
    /// Called internally by [`crate::PauboxClient::forms`].
    pub(crate) fn with_http(http: reqwest::Client) -> Self {
        let mut base_url = Url::parse(FORMS_BASE_URL).expect("hardcoded URL is valid");
        ensure_trailing_slash(&mut base_url);
        Self {
            http,
            base_url,
            api_key: None,
        }
    }

    /// Retrieve a form definition by its UUID.
    ///
    /// # Errors
    /// - [`PauboxError::Http`] — form not found (404) or server error
    /// - [`PauboxError::Request`] — network failure
    /// - [`PauboxError::Deserialize`] — unexpected response shape
    ///
    /// # Example
    /// ```no_run
    /// use paubox::forms::FormsClient;
    ///
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FormsClient::new();
    /// let form = client.get_form("550e8400-e29b-41d4-a716-446655440000").await?;
    /// println!("{}: active={}", form.title, form.active);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn get_form(&self, form_id: &str) -> Result<Form, PauboxError> {
        let url = self
            .base_url
            .join(&format!("public/form_data/{}", form_id))?;

        let resp = self
            .http
            .get(url)
            .header("Accept", "application/json")
            .send()
            .await?;

        handle_response::<Form>(resp).await
    }

    /// Submit a respondent's answers for a form.
    ///
    /// Returns `Ok(())` on success (HTTP 201).  The maximum request size is
    /// 250 MB (including attachments).
    ///
    /// # Errors
    /// - [`PauboxError::Validation`] — `form_data` is null or empty (validated
    ///   before the network call)
    /// - [`PauboxError::Http`] — form not found (404), bad request (400), the
    ///   form requires hCaptcha and there is no API key that can access it (422),
    ///   or server error
    /// - [`PauboxError::Request`] — network failure
    ///
    /// # Example
    /// ```no_run
    /// use paubox::forms::{FormsClient, FormSubmission};
    /// use serde_json::json;
    ///
    /// # #[tokio::main]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = FormsClient::new();
    /// let submission = FormSubmission::builder()
    ///     .form_data(json!({"email": "jane@example.com", "consent": true}))
    ///     .build()?;
    /// client.submit_form("550e8400-e29b-41d4-a716-446655440000", &submission).await?;
    /// # Ok(())
    /// # }
    /// ```
    pub async fn submit_form(
        &self,
        form_id: &str,
        submission: &FormSubmission,
    ) -> Result<(), PauboxError> {
        let url = self
            .base_url
            .join(&format!("api/forms/{}/submissions", form_id))?;

        // Sends no key at first. A form that requires hCaptcha refuses that and takes
        // a key that can access it instead, so the response is sent again with the key,
        // if there is one. The refused request stored nothing, so this can't create a
        // duplicate. A key sent up front would also let a response into an unpublished form.
        match (
            self.post_submission(&url, submission, None).await,
            &self.api_key,
        ) {
            (Err(err), Some(api_key)) if is_captcha_required(&err) => {
                self.post_submission(&url, submission, Some(api_key)).await
            }
            (result, _) => result,
        }
    }

    async fn post_submission(
        &self,
        url: &Url,
        submission: &FormSubmission,
        api_key: Option<&str>,
    ) -> Result<(), PauboxError> {
        let mut request = self
            .http
            .post(url.clone())
            .header("Content-Type", "application/json")
            .json(submission);
        if let Some(api_key) = api_key {
            request = request.bearer_auth(api_key);
        }
        let resp = request.send().await?;

        let status = resp.status().as_u16();
        if resp.status().is_success() {
            Ok(())
        } else {
            let body = resp.text().await.unwrap_or_default();
            Err(PauboxError::Http { status, body })
        }
    }
}

fn is_captcha_required(err: &PauboxError) -> bool {
    let PauboxError::Http { status: 422, body } = err else {
        return false;
    };
    serde_json::from_str::<serde_json::Value>(body)
        .is_ok_and(|body| body["code"] == "captcha_required")
}

impl Default for FormsClient {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// Shared response handler
// ---------------------------------------------------------------------------

async fn handle_response<T>(resp: reqwest::Response) -> Result<T, PauboxError>
where
    T: serde::de::DeserializeOwned,
{
    let status = resp.status();
    if status.is_success() {
        let text = resp.text().await?;
        let parsed = serde_json::from_str::<T>(&text)?;
        Ok(parsed)
    } else {
        let status_u16 = status.as_u16();
        let body = resp.text().await.unwrap_or_default();
        Err(PauboxError::Http {
            status: status_u16,
            body,
        })
    }
}
