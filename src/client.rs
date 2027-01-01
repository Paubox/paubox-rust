//! Core client: credential storage and shared HTTP transport.

#[cfg(feature = "email")]
use std::env;
#[cfg(feature = "email")]
use url::Url;

#[cfg(feature = "email")]
use crate::error::PauboxError;

#[cfg(all(feature = "email", feature = "forms"))]
use crate::forms::FormsClient;

#[cfg(feature = "email")]
const DEFAULT_EMAIL_BASE: &str = "https://api.paubox.com/v1/email/";
#[cfg(feature = "forms")]
const DEFAULT_FORMS_BASE: &str = "https://api.paubox.com/v1/forms";
// The public gateway exposes only /v1/webhooks/endpoints and rewrites it onto
// the service's own /v1/endpoints, so the producers' event-ingest route is not
// reachable from here. The bare base is deliberately unrouted; every request
// carries the /endpoints resource.
#[cfg(feature = "webhooks")]
const DEFAULT_WEBHOOKS_BASE: &str = "https://api.paubox.com/v1/webhooks";

/// Client for the Paubox Email API.
///
/// Holds API credentials and a shared [`reqwest::Client`] for connection
/// pooling.  Create once and reuse across requests.
///
/// # Example
/// ```no_run
/// use paubox::PauboxClient;
///
/// let client = PauboxClient::new("my-api-key");
/// ```
#[cfg(feature = "email")]
#[derive(Debug, Clone)]
pub struct PauboxClient {
    pub(crate) api_key: String,
    pub(crate) http: reqwest::Client,
    /// Base URL for the Email API; defaults to `https://api.paubox.com/v1/email/`.
    pub(crate) base_url: Url,
}

#[cfg(feature = "email")]
impl PauboxClient {
    /// Create a new client with the given API key.
    ///
    /// The base URL defaults to `https://api.paubox.com/v1/email/`.
    pub fn new(api_key: impl Into<String>) -> Self {
        let api_key = api_key.into();
        let base_url = Url::parse(DEFAULT_EMAIL_BASE).expect("hardcoded URL is valid");
        Self {
            api_key,
            http: reqwest::Client::new(),
            base_url,
        }
    }

    /// Create a [`PauboxClientBuilder`] for configuring optional parameters
    /// such as a custom base URL or request timeout.
    pub fn builder() -> PauboxClientBuilder {
        PauboxClientBuilder::default()
    }

    /// Create a client from environment variables.
    ///
    /// Reads:
    /// - `PAUBOX_API_KEY` — your API key
    ///
    /// # Errors
    /// Returns [`PauboxError::EnvVar`] if the variable is absent or empty.
    pub fn from_env() -> Result<Self, PauboxError> {
        let api_key = env_required("PAUBOX_API_KEY")?;
        Ok(Self::new(api_key))
    }

    /// Return a [`FormsClient`] that reuses this client's HTTP connection pool.
    ///
    /// The Forms API requires no authentication, so this client's API key is not
    /// passed on; this is a convenience accessor. To submit to forms that require
    /// hCaptcha, add a key with [`FormsClient::with_api_key`].
    #[cfg(feature = "forms")]
    pub fn forms(&self) -> FormsClient {
        FormsClient::with_http(self.http.clone())
    }

    /// Authorization header value: `Token token={api_key}`.
    pub(crate) fn auth_header(&self) -> String {
        format!("Token token={}", self.api_key)
    }
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

/// Builder for [`PauboxClient`] supporting optional overrides.
///
/// # Example
/// ```no_run
/// use paubox::PauboxClient;
/// use url::Url;
/// use std::time::Duration;
///
/// let client = PauboxClient::builder()
///     .api_key("my-key")
///     .timeout(Duration::from_secs(30))
///     .build()
///     .unwrap();
/// ```
#[cfg(feature = "email")]
#[derive(Debug, Default)]
pub struct PauboxClientBuilder {
    api_key: Option<String>,
    base_url: Option<Url>,
    timeout: Option<std::time::Duration>,
    http_client: Option<reqwest::Client>,
}

#[cfg(feature = "email")]
impl PauboxClientBuilder {
    /// Set the API key.
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Override the Email API base URL (useful for testing).
    pub fn base_url(mut self, url: Url) -> Self {
        self.base_url = Some(url);
        self
    }

    /// Set a request timeout applied to every HTTP call.
    pub fn timeout(mut self, duration: std::time::Duration) -> Self {
        self.timeout = Some(duration);
        self
    }

    /// Provide a pre-configured [`reqwest::Client`].
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http_client = Some(client);
        self
    }

    /// Consume the builder and produce a [`PauboxClient`].
    ///
    /// # Errors
    /// Returns [`PauboxError::Validation`] if `api_key` was not set.
    pub fn build(self) -> Result<PauboxClient, PauboxError> {
        let api_key = self
            .api_key
            .ok_or_else(|| PauboxError::Validation("api_key is required".into()))?;

        let mut base_url = match self.base_url {
            Some(u) => u,
            None => Url::parse(DEFAULT_EMAIL_BASE).expect("hardcoded URL is valid"),
        };
        ensure_trailing_slash(&mut base_url);

        let http = match self.http_client {
            Some(c) => c,
            None => {
                let mut builder = reqwest::Client::builder();
                if let Some(t) = self.timeout {
                    builder = builder.timeout(t);
                }
                builder.build().map_err(PauboxError::Request)?
            }
        };

        Ok(PauboxClient {
            api_key,
            http,
            base_url,
        })
    }
}

/// Ensure the URL's path ends with `/`.
///
/// [`Url::join`] treats the last path segment as a file and replaces it unless
/// the path ends with a slash.  Normalising base URLs this way keeps the
/// final path segment (e.g. the Forms `/forms` segment, or a custom override's
/// path) intact when endpoint paths are joined on.
pub(crate) fn ensure_trailing_slash(url: &mut url::Url) {
    if !url.path().ends_with('/') {
        let with_slash = format!("{}/", url.path());
        url.set_path(&with_slash);
    }
}

/// Return env var value or `PauboxError::EnvVar` if absent/empty.
#[cfg(feature = "email")]
pub(crate) fn env_required(name: &str) -> Result<String, PauboxError> {
    env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| PauboxError::EnvVar(name.to_owned()))
}

/// Default Forms base URL constant, re-exported for `FormsClient`.
#[cfg(feature = "forms")]
pub(crate) const FORMS_BASE_URL: &str = DEFAULT_FORMS_BASE;

/// Default webhooks base URL constant, re-exported for `WebhooksClient`.
#[cfg(feature = "webhooks")]
pub(crate) const WEBHOOKS_BASE_URL: &str = DEFAULT_WEBHOOKS_BASE;
