//! Mocked unit tests for the Paubox Forms API client.

use paubox::{
    forms::{FormAttachment, FormSubmission, FormsClient},
    PauboxError,
};
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

async fn make_client(server: &MockServer) -> FormsClient {
    // Include the `/forms` base segment (without a trailing slash) so these
    // tests assert the client preserves it when joining endpoint paths
    // (regression test for the dropped-segment bug).
    let base_url = url::Url::parse(&format!("{}/forms", server.uri())).unwrap();
    FormsClient::with_base_url(base_url)
}

// ---------------------------------------------------------------------------
// get_form — happy path
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_form_parses_response() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/forms/public/form_data/test-uuid"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": "test-uuid",
            "title": "Patient Intake",
            "description": "Initial intake form",
            "form_html": "<form>...</form>",
            "form_json": {"fields": ["first_name", "last_name"]},
            "form_css": "body { font-family: sans-serif; }",
            "active": true,
            "signable": false,
            "submission_count": 42,
            "customer_id": 1,
            "created_at": "2024-01-01T00:00:00Z",
            "updated_at": "2024-06-01T00:00:00Z"
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;
    let form = client.get_form("test-uuid").await.unwrap();

    assert_eq!(form.id, "test-uuid");
    assert_eq!(form.title, "Patient Intake");
    assert_eq!(form.description.as_deref(), Some("Initial intake form"));
    assert!(form.active);
    assert!(!form.signable);
    assert_eq!(form.submission_count, 42);
}

// ---------------------------------------------------------------------------
// get_form — 404
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_form_404_returns_http_error() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/forms/public/form_data/missing"))
        .respond_with(ResponseTemplate::new(404).set_body_string("Not Found"))
        .mount(&server)
        .await;

    let client = make_client(&server).await;
    let err = client.get_form("missing").await.unwrap_err();

    match err {
        PauboxError::Http { status, .. } => assert_eq!(status, 404),
        other => panic!("unexpected: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// get_form — malformed JSON
// ---------------------------------------------------------------------------

#[tokio::test]
async fn get_form_malformed_json_returns_deserialize_error() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/forms/public/form_data/bad"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{invalid json"))
        .mount(&server)
        .await;

    let client = make_client(&server).await;
    let err = client.get_form("bad").await.unwrap_err();

    assert!(matches!(err, PauboxError::Deserialize(_)));
}

// ---------------------------------------------------------------------------
// submit_form — happy path
// ---------------------------------------------------------------------------

#[tokio::test]
async fn submit_form_201_returns_ok() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/forms/api/forms/test-uuid/submissions"))
        .respond_with(ResponseTemplate::new(201))
        .mount(&server)
        .await;

    let client = make_client(&server).await;
    let submission = FormSubmission::builder()
        .form_data(json!({"first_name": "Jane"}))
        .build()
        .unwrap();

    client.submit_form("test-uuid", &submission).await.unwrap();
}

// ---------------------------------------------------------------------------
// submit_form — 400 bad request
// ---------------------------------------------------------------------------

#[tokio::test]
async fn submit_form_400_returns_http_error() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/forms/api/forms/test-uuid/submissions"))
        .respond_with(ResponseTemplate::new(400).set_body_string("Bad Request"))
        .mount(&server)
        .await;

    let client = make_client(&server).await;
    let submission = FormSubmission::builder()
        .form_data(json!({"x": "y"}))
        .build()
        .unwrap();

    let err = client
        .submit_form("test-uuid", &submission)
        .await
        .unwrap_err();

    match err {
        PauboxError::Http { status, .. } => assert_eq!(status, 400),
        other => panic!("unexpected: {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// submit_form — forms that require hCaptcha
// ---------------------------------------------------------------------------

const CAPTCHA_REQUIRED: &str =
    r#"{"message":"This form needs an hCaptcha check.","code":"captcha_required"}"#;

/// Submits to a form that answers a request without a key with `status` and
/// `body`, and takes only the key "owner". Returns the result and the
/// Authorization header of each request.
async fn submit_with_key(
    api_key: &str,
    status: u16,
    body: &str,
) -> (Result<(), PauboxError>, Vec<Option<String>>) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(header("Authorization", "Bearer owner"))
        .respond_with(ResponseTemplate::new(201))
        .with_priority(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(status).set_body_string(body))
        .mount(&server)
        .await;

    let submission = FormSubmission::builder()
        .form_data(json!({"first_name": "Jane"}))
        .build()
        .unwrap();
    let client = make_client(&server).await.with_api_key(api_key);
    let result = client.submit_form("test-uuid", &submission).await;

    let requests = server.received_requests().await.unwrap();
    assert!(requests.iter().all(|r| r.body == requests[0].body));
    let keys = requests
        .iter()
        .map(|r| {
            r.headers
                .get("Authorization")
                .map(|v| v.to_str().unwrap().to_owned())
        })
        .collect();
    (result, keys)
}

#[tokio::test]
async fn submit_form_keeps_the_key_back_from_an_ordinary_form() {
    let (result, keys) = submit_with_key("owner", 201, "").await;
    result.unwrap();
    assert_eq!(keys, [None]);
}

#[tokio::test]
async fn submit_form_sends_the_key_once_the_form_requires_captcha() {
    let (result, keys) = submit_with_key("owner", 422, CAPTCHA_REQUIRED).await;
    result.unwrap();
    assert_eq!(keys, [None, Some("Bearer owner".to_owned())]);
}

#[tokio::test]
async fn submit_form_fails_when_the_key_cannot_access_the_form() {
    let (result, keys) = submit_with_key("other", 422, CAPTCHA_REQUIRED).await;
    assert!(
        matches!(result, Err(PauboxError::Http { status: 422, body }) if body == CAPTCHA_REQUIRED)
    );
    assert_eq!(keys.len(), 2);
}

#[tokio::test]
async fn submit_form_does_not_send_the_key_otherwise() {
    for (api_key, status, body) in [
        ("", 422, CAPTCHA_REQUIRED),
        (" ", 422, CAPTCHA_REQUIRED),
        ("owner", 422, r#"{"message":"x","code":"captcha_failed"}"#),
        ("owner", 422, "plain text"),
        ("owner", 404, CAPTCHA_REQUIRED),
    ] {
        let (result, keys) = submit_with_key(api_key, status, body).await;
        assert!(result.is_err());
        assert_eq!(keys, [None], "{api_key:?} {status} {body}");
    }
}

#[test]
fn debug_output_leaves_the_key_out() {
    let client = FormsClient::new().with_api_key("secret-key");
    assert!(!format!("{client:?}").contains("secret-key"));
}

// ---------------------------------------------------------------------------
// FormSubmission builder — validation
// ---------------------------------------------------------------------------

#[test]
fn form_submission_builder_missing_data_fails() {
    let err = FormSubmission::builder().build().unwrap_err();
    assert!(matches!(err, PauboxError::Validation(_)));
}

#[test]
fn form_submission_builder_null_data_fails() {
    let err = FormSubmission::builder()
        .form_data(json!(null))
        .build()
        .unwrap_err();
    assert!(matches!(err, PauboxError::Validation(_)));
}

// ---------------------------------------------------------------------------
// FormAttachment helpers
// ---------------------------------------------------------------------------

#[test]
fn form_attachment_from_bytes_encodes_correctly() {
    let att = FormAttachment::from_bytes("test.txt", b"hello");
    // base64 of "hello" is "aGVsbG8="
    assert_eq!(att.content, "aGVsbG8=");
    assert_eq!(att.name, "test.txt");
}

#[test]
fn form_attachment_from_base64_stores_as_is() {
    let att = FormAttachment::from_base64("file.pdf", "aGVsbG8=");
    assert_eq!(att.content, "aGVsbG8=");
}

// ---------------------------------------------------------------------------
// Integration test stubs (no credentials needed — Forms API is public)
// ---------------------------------------------------------------------------

#[tokio::test]
#[ignore = "requires a live Paubox form UUID in env var PAUBOX_FORM_ID"]
async fn live_get_form() {
    let form_id = std::env::var("PAUBOX_FORM_ID").expect("PAUBOX_FORM_ID not set");
    let client = FormsClient::new();
    let form = client.get_form(&form_id).await.unwrap();
    println!("{:#?}", form);
}
