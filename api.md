# Paubox Rust SDK — API Reference

## Overview

The SDK exposes three independent clients and shared error/helper types:

| Type | Module | Auth required | API Base URL |
|------|--------|:-------------:|--------------|
| `PauboxClient` | `paubox` | Yes — `Token token=<key>` | `https://api.paubox.com/v1/email/` |
| `FormsClient` | `paubox::forms` | No | `https://api.paubox.com/v1/forms` |
| `WebhooksClient` | `paubox::webhooks` | Yes — `Bearer <scoped key>` | `https://api.paubox.com/v1/webhooks` |

All three are reachable from the top-level `paubox` crate:

```rust
use paubox::{PauboxClient, PauboxError};
use paubox::forms::FormsClient;
use paubox::webhooks::WebhooksClient;
```

Each sits behind a cargo feature, all enabled by default:

```toml
paubox = { version = "2", default-features = false, features = ["webhooks"] }
```

---

## `PauboxClient`

Holds API credentials and a shared HTTP connection pool.  Create once and reuse.

### Constructors

#### `PauboxClient::new(api_key) -> PauboxClient`

| Parameter | Type | Description |
|-----------|------|-------------|
| `api_key` | `impl Into<String>` | Your Paubox API key |

Uses the default Email API base URL (`https://api.paubox.com/v1/email/`).  Use `PauboxClient::builder()` to override the base URL or timeout.

#### `PauboxClient::from_env() -> Result<PauboxClient, PauboxError>`

Reads credentials from environment variables:

| Variable | Description |
|----------|-------------|
| `PAUBOX_API_KEY` | API key |

Returns `PauboxError::EnvVar` if the variable is absent or empty.

#### `PauboxClient::builder() -> PauboxClientBuilder`

Returns a builder supporting optional overrides.

### `PauboxClientBuilder`

| Method | Type | Description |
|--------|------|-------------|
| `.api_key(key)` | `impl Into<String>` | **Required.** API key |
| `.base_url(url)` | `url::Url` | Override the Email API base URL (useful for testing) |
| `.timeout(duration)` | `std::time::Duration` | Per-request timeout |
| `.build()` | — | Returns `Result<PauboxClient, PauboxError>` |

### `PauboxClient::forms() -> FormsClient`

Returns a `FormsClient` that reuses the same underlying HTTP connection pool.

---

## Email API — `PauboxClient` methods

### `send_message(message: &Message) -> Result<SendResponse, PauboxError>`

Send a message through the Paubox Email API.

```
POST https://api.paubox.com/v1/email/messages
Authorization: Token token={api_key}
Content-Type: application/json
```

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `message` | `&Message` | The message to send. Use `Message::builder()` to construct. |

**Returns** `SendResponse` on success (HTTP 200).

**Errors**
- `PauboxError::Auth` — invalid credentials (HTTP 401)
- `PauboxError::Http` — other non-2xx responses
- `PauboxError::Request` — network or TLS failure
- `PauboxError::Deserialize` — unexpected response body

---

### `get_email_disposition(source_tracking_id: &str) -> Result<DispositionResponse, PauboxError>`

Retrieve per-recipient delivery status for a sent message.

```
GET https://api.paubox.com/v1/email/message_receipt?sourceTrackingId={id}
Authorization: Token token={api_key}
```

**Parameters**

| Parameter | Type | Description |
|-----------|------|-------------|
| `source_tracking_id` | `&str` | Value from `SendResponse::source_tracking_id` |

**Returns** `DispositionResponse` on success.

---

### `api_status() -> Result<(), PauboxError>`

Check that the API is reachable and credentials are valid.

```
GET https://api.paubox.com/v1/email/
Authorization: Token token={api_key}
```

Returns `Ok(())` on success.

---

## `Message`

Use `Message::builder()` to construct.

### Required fields

| Field | Type | Description |
|-------|------|-------------|
| `from` | `String` | Sender email address |
| `to` | `Vec<String>` | One or more recipient email addresses |
| `subject` | `String` | Email subject line |

### Optional fields

| Field | Type | Description |
|-------|------|-------------|
| `reply_to` | `Option<String>` | Reply-to address |
| `cc` | `Option<Vec<String>>` | CC recipients |
| `bcc` | `Option<Vec<String>>` | BCC recipients |
| `text_content` | `Option<String>` | Plain-text body |
| `html_content` | `Option<String>` | HTML body (auto-base64-encoded on the wire) |
| `attachments` | `Vec<Attachment>` | File attachments |
| `allow_non_tls` | `Option<bool>` | Allow non-TLS delivery (non-PHI only) |
| `force_secure_notification` | `Option<bool>` | Force secure portal notification |

### `MessageBuilder` methods

All setter methods return `Self` for chaining.  Call `.build()` to validate and produce a `Message`.

| Method | Description |
|--------|-------------|
| `.from(address)` | Set sender |
| `.to(addresses)` | Add recipients (accepts any `IntoIterator`) |
| `.subject(subject)` | Set subject |
| `.reply_to(address)` | Set reply-to |
| `.cc(addresses)` | Set CC list |
| `.bcc(addresses)` | Set BCC list |
| `.text_content(text)` | Set plain-text body |
| `.html_content(html)` | Set HTML body |
| `.attachment(att)` | Add one attachment |
| `.attachments(atts)` | Add multiple attachments |
| `.allow_non_tls(bool)` | Set allowNonTLS flag |
| `.force_secure_notification(bool)` | Set forceSecureNotification flag |
| `.build()` | Returns `Result<Message, PauboxError>` |

---

## `Attachment`

| Field | Type | Description |
|-------|------|-------------|
| `file_name` | `String` | Filename shown to recipient |
| `content_type` | `String` | MIME type (e.g. `"application/pdf"`) |
| `content` | `String` | Base64-encoded file contents |

### Constructors

#### `Attachment::from_bytes(file_name, content_type, data: &[u8]) -> Attachment`

Base64-encodes `data` automatically.

#### `Attachment::from_base64(file_name, content_type, content) -> Attachment`

Accepts an already-encoded string.

---

## `SendResponse`

| Field | Type | Description |
|-------|------|-------------|
| `source_tracking_id` | `String` | Pass to `get_email_disposition()` to check status |
| `message` | `String` | Human-readable confirmation from the API |

---

## `DispositionResponse`

| Field | Type | Description |
|-------|------|-------------|
| `source_tracking_id` | `String` | The tracking ID queried |
| `message_deliveries` | `Vec<MessageDelivery>` | Per-recipient delivery records |
| `errors` | `Vec<ApiError>` | API-level errors, if any |

### `MessageDelivery`

| Field | Type | Description |
|-------|------|-------------|
| `recipient` | `String` | Recipient email address |
| `delivery_status` | `String` | e.g. `"delivered"`, `"bounced"`, `"pending"` |
| `delivery_time` | `Option<String>` | ISO 8601 delivery timestamp; `None` if not yet delivered |
| `opened_status` | `String` | `"opened"` or `"unopened"` |
| `opened_time` | `Option<String>` | ISO 8601 open timestamp; `None` if not yet opened |

### `ApiError`

| Field | Type | Description |
|-------|------|-------------|
| `code` | `Option<serde_json::Value>` | Numeric error code |
| `status` | `Option<String>` | Short status label |
| `title` | `Option<String>` | Human-readable title |
| `details` | `Option<String>` | Additional detail |

---

## `FormsClient`

Client for the Paubox Forms API.  No authentication required, except to submit to a form that
requires hCaptcha.

### Constructors

#### `FormsClient::new() -> FormsClient`

Uses the default Forms API base URL (`https://api.paubox.com/v1/forms`).

#### `FormsClient::with_base_url(url: Url) -> FormsClient`

Override the base URL (useful for testing with a mock server).

#### `with_api_key(self, api_key: impl Into<String>) -> FormsClient`

Set an API key with the `forms` scope, for submitting to forms that require hCaptcha. A key set on
`PauboxClient` is not passed on by `PauboxClient::forms()`.

### `get_form(form_id: &str) -> Result<Form, PauboxError>`

Retrieve a form definition by UUID.

```
GET https://api.paubox.com/v1/forms/public/form_data/{form_id}
```

**Returns** `Form` on success (HTTP 200).  
**Errors** `PauboxError::Http { status: 404, .. }` if the form is not found.

---

### `submit_form(form_id: &str, submission: &FormSubmission) -> Result<(), PauboxError>`

Submit a respondent's answers.  Maximum request size: **250 MB**.

```
POST https://api.paubox.com/v1/forms/api/forms/{form_id}/submissions
Content-Type: application/json
```

**Returns** `Ok(())` on success (HTTP 201).  
**Errors** `PauboxError::Http { status: 400, .. }` for missing/invalid `form_data`,
`PauboxError::Http { status: 404, .. }` if the form is not found.

**Forms that require hCaptcha:** only a person on the form page can pass that check. For such a form, `submit_form` sends the response with the client's API key instead (`with_api_key`). The key needs the `forms` scope and access to the form, and is sent only when the form asks for it. Without such a key nothing is submitted, and the method returns `PauboxError::Http { status: 422, .. }`.

---

## `Form`

| Field | Type | Description |
|-------|------|-------------|
| `id` | `String` | UUID of the form |
| `title` | `String` | Form title |
| `description` | `Option<String>` | Optional description |
| `form_html` | `Option<String>` | Rendered HTML for embedding |
| `form_json` | `Option<serde_json::Value>` | JSON schema describing form fields |
| `form_css` | `Option<String>` | CSS styles |
| `active` | `bool` | Whether the form is accepting submissions |
| `signable` | `bool` | Whether the form supports electronic signatures |
| `submission_count` | `u64` | Total submissions received |
| `customer_id` | `u64` | Owning Paubox customer ID |
| `created_at` | `String` | ISO 8601 creation timestamp |
| `updated_at` | `String` | ISO 8601 last-updated timestamp |

---

## `FormSubmission`

| Field | Type | Description |
|-------|------|-------------|
| `form_data` | `serde_json::Value` | Key-value pairs matching the form's `form_json` schema |
| `attachments` | `Vec<FormAttachment>` | Optional file attachments |

### `FormSubmissionBuilder` methods

| Method | Description |
|--------|-------------|
| `.form_data(value)` | **Required.** Set form field data |
| `.attachment(att)` | Add one attachment |
| `.attachments(atts)` | Add multiple attachments |
| `.build()` | Returns `Result<FormSubmission, PauboxError>` |

---

## `FormAttachment`

| Field | Type | Description |
|-------|------|-------------|
| `name` | `String` | Filename (e.g. `"consent.pdf"`) |
| `content` | `String` | Base64-encoded file contents |

### Constructors

#### `FormAttachment::from_bytes(name, data: &[u8]) -> FormAttachment`

#### `FormAttachment::from_base64(name, content) -> FormAttachment`

---

## Email API marketing resources — `PauboxClient` methods

Contacts, segments, topics, events, broadcasts, automations, templates, suppressions and the rest of the Paubox Email API's marketing resources are methods on the same `PauboxClient`. They use the same base URL (`https://api.paubox.com/v1/email/`, or whatever you pass to `.base_url()`), the same API key and the same `Authorization: Token token={api_key}` header as `send_message`. A key with either the `email_api` or the `marketing` scope works; there is no separate key.

Every type below lives in `paubox::marketing`:

```rust
use paubox::marketing::*;
use paubox::PauboxClient;
```

### Conventions

| | |
|---|---|
| Creates and updates | Return `ObjectRef { object, id }`, except where noted (templates, suppressions, imports and exports return the whole resource). |
| Deletes | Return `Deleted { object, id, deleted: true }`. Contacts return `DeletedContact`, which adds `restorable_until`. |
| Lists | Return `List<T> { object: "list", has_more, data: Vec<T> }`, newest first. |
| Paging | `ListParams { limit, after, before }` — `limit` is 1–100 (default 20); `after` is the last `id` you have (next, older page), `before` the first (previous, newer page). Setting both is a 422. List methods with filters take their own `List…Params` struct, which carries the same three fields. |
| Filters with several values | `Vec<String>` fields (`status`, `metrics`, `dimensions`, `segment_id`, …) are sent comma-separated. Empty vectors and `None` fields are left out of the query. |
| Clearing a field | In `Update…` structs, nullable fields are `Option<Option<T>>`: `None` leaves the field alone, `Some(None)` sends `null` to clear it, `Some(Some(v))` sets it. For `serde_json::Value` fields, `Some(Value::Null)` clears. |
| Free-form shapes | Segment filters, automation `steps`/`connections`, event schemas and payloads, contact property values and template `editor_json` are `serde_json::Value`, matching the JSON in the API reference. |
| Ids in paths | Contacts take an id or an email address; events an id or a name; templates an id or an alias; suppressions an id or an email address. Ids are percent-encoded into the path; an empty id, `.` or `..` is rejected with `PauboxError::Validation` before any request. |
| Timestamps | RFC 3339 strings. |
| Errors | Marketing resources answer errors with `{"statusCode", "name", "message"}`; templates, template folders and suppressions answer authentication failures (bad key or inactive account) with `{"errors": [{"code", "title", "details"}]}` instead. Both map onto the existing variants: HTTP 401 becomes `PauboxError::Auth(text)`, anything else `PauboxError::Http { status, body: text }`, where `text` is `"name: message"` (or `"title: details"` for the second format). Split on the first `": "` to switch on `name` (`not_found`, `conflict`, `validation_error`, `invalid_api_key`, …). A body in neither shape is passed through unchanged. See [`PauboxError`](#pauboxerror). |

```rust
let mut params = ListContactsParams { limit: Some(100), ..Default::default() };
loop {
    let page = client.list_contacts(&params).await?;
    for contact in &page.data {
        println!("{}", contact.email);
    }
    if !page.has_more {
        break;
    }
    params.after = page.data.last().map(|c| c.id.clone());
}
```

### Contacts

| Method | Route | Returns |
|---|---|---|
| `list_contacts(&ListContactsParams)` | `GET /contacts` | `List<ContactSummary>` |
| `create_contact(&CreateContact)` | `POST /contacts` | `CreatedContact` (`object`, `id`, `restored`) |
| `get_contact(contact: &str)` | `GET /contacts/{contact}` | `Contact` |
| `update_contact(contact, &UpdateContact)` | `PATCH /contacts/{contact}` | `ObjectRef` |
| `delete_contact(contact)` | `DELETE /contacts/{contact}` | `DeletedContact` |
| `restore_contact(contact)` | `POST /contacts/{contact}/restore` | `ObjectRef` |
| `list_contact_segments(contact, &ListParams)` | `GET /contacts/{contact}/segments` | `List<ContactSegment>` |
| `add_contact_to_segment(contact, segment_id)` | `POST /contacts/{contact}/segments/{segment_id}` | `ObjectRef` |
| `remove_contact_from_segment(contact, segment_id)` | `DELETE /contacts/{contact}/segments/{segment_id}` | `Deleted` |
| `list_contact_topics(contact, &ListParams)` | `GET /contacts/{contact}/topics` | `List<ContactTopic>` |
| `update_contact_topics(contact, &UpdateContactTopics)` | `PATCH /contacts/{contact}/topics` | `ObjectRef` |
| `list_contact_activity(contact, &ListContactActivityParams)` | `GET /contacts/{contact}/activity` | `List<ActivityItem>` |
| `get_contact_engagement(contact)` | `GET /contacts/{contact}/engagement` | `ContactEngagement` |
| `list_contact_consent_history(contact, &ListParams)` | `GET /contacts/{contact}/consent-history` | `List<ConsentRecord>` |

`ListContactsParams`: `segment_id`, `search`, `deleted`, `status` (`Vec<String>` of `subscribed`/`unsubscribed`/`deleted`), plus paging. `DELETE` is a soft delete; the contact can be restored for 30 days.

```rust
use serde_json::json;

let created = client.create_contact(&CreateContact {
    email: "jane@example.com".into(),
    first_name: Some("Jane".into()),
    properties: Some([("plan".to_string(), json!("pro"))].into()),
    ..Default::default()
}).await?;

let contact = client.get_contact("jane@example.com").await?;

client.update_contact(&created.id, &UpdateContact {
    last_name: Some(None),
    ..Default::default()
}).await?;

client.update_contact_topics("jane@example.com", &UpdateContactTopics {
    topics: vec![TopicSubscriptionInput { id: topic_id.into(), subscription: "opt_out".into() }],
}).await?;
```

### Contact properties

| Method | Route | Returns |
|---|---|---|
| `list_contact_properties(&ListParams)` | `GET /contact-properties` | `List<ContactProperty>` |
| `create_contact_property(&CreateContactProperty)` | `POST /contact-properties` | `ObjectRef` |
| `get_contact_property(id)` | `GET /contact-properties/{id}` | `ContactProperty` |
| `update_contact_property(id, &UpdateContactProperty)` | `PATCH /contact-properties/{id}` | `ObjectRef` |
| `delete_contact_property(id)` | `DELETE /contact-properties/{id}` | `Deleted` |

```rust
client.create_contact_property(&CreateContactProperty {
    key: "plan".into(),
    property_type: "string".into(),
    label: Some("Plan".into()),
    fallback_value: Some(json!("free")),
}).await?;
```

### Contact imports

| Method | Route | Returns |
|---|---|---|
| `list_contact_imports(&ListContactImportsParams)` | `GET /contacts/imports` | `List<ContactImport>` |
| `create_contact_import(&CreateContactImport)` | `POST /contacts/imports` | `ContactImport` |
| `get_contact_import(id)` | `GET /contacts/imports/{id}` | `ContactImport` |
| `preview_contact_import(id)` | `GET /contacts/imports/{id}/preview` | `ContactImportPreview` |
| `start_contact_import(id, &StartContactImport)` | `POST /contacts/imports/{id}/start` | `ContactImport` |

`create_contact_import` uses the presigned-upload flow: the returned import's `upload` has the `url`, `method` (`PUT`) and `headers` to upload the file with, using any HTTP client. Then preview, start with a `ColumnMap`, and poll `get_contact_import` until `status` is `completed`, `failed` or `stopped`.

```rust
let import = client.create_contact_import(&CreateContactImport {
    file_name: "contacts.csv".into(),
    content_type: "text/csv".into(),
    size_bytes: 48213,
}).await?;
// PUT the file to import.upload.unwrap().url ...
let preview = client.preview_contact_import(&import.id).await?;
client.start_contact_import(&import.id, &StartContactImport {
    column_map: preview.suggested_column_map,
    on_conflict: Some("upsert".into()),
    ..Default::default()
}).await?;
```

### Segments

| Method | Route | Returns |
|---|---|---|
| `list_segments(&ListSegmentsParams)` | `GET /segments` | `List<Segment>` |
| `create_segment(&CreateSegment)` | `POST /segments` | `ObjectRef` |
| `preview_segment(filter: &Value)` | `POST /segments/preview` | `SegmentPreview` |
| `get_segment_metrics(&SegmentMetricsParams)` | `GET /segments/metrics` | `Metrics` |
| `get_segment(id)` | `GET /segments/{id}` | `Segment` |
| `update_segment(id, &UpdateSegment)` | `PATCH /segments/{id}` | `ObjectRef` |
| `delete_segment(id)` | `DELETE /segments/{id}` | `Deleted` |
| `list_segment_contacts(id, &ListParams)` | `GET /segments/{id}/contacts` | `List<ContactSummary>` |
| `link_segment_form(id, form_id)` | `POST /segments/{id}/forms` | `ObjectRef` |
| `unlink_segment_form(id, form_id)` | `DELETE /segments/{id}/forms/{form_id}` | `ObjectRef` |

Omit `filter` for a static segment. `link_segment_form` adds everyone who submits that Paubox Forms form to the segment.

```rust
let filter = json!({"type": "rule", "field": "contact.properties.plan", "operator": "eq", "value": "pro"});
let preview = client.preview_segment(&filter).await?;
println!("{} contacts match", preview.contacts_count);
let segment = client.create_segment(&CreateSegment { name: "Pro plan".into(), filter: Some(filter) }).await?;
client.link_segment_form(&segment.id, "your-form-id").await?;
```

### Topics

| Method | Route | Returns |
|---|---|---|
| `list_topics(&ListParams)` | `GET /topics` | `List<Topic>` |
| `create_topic(&CreateTopic)` | `POST /topics` | `ObjectRef` |
| `get_topic(id)` | `GET /topics/{id}` | `Topic` |
| `update_topic(id, &UpdateTopic)` | `PATCH /topics/{id}` | `ObjectRef` |
| `delete_topic(id)` | `DELETE /topics/{id}` | `Deleted` |

```rust
client.create_topic(&CreateTopic {
    name: "Product news".into(),
    default_subscription: "opt_in".into(),
    visibility: Some("public".into()),
    ..Default::default()
}).await?;
```

### Events

| Method | Route | Returns |
|---|---|---|
| `list_events(&ListEventsParams)` | `GET /events` | `List<EventDefinition>` |
| `create_event(&CreateEvent)` | `POST /events` | `ObjectRef` |
| `send_event(&SendEvent)` | `POST /events/send` | `SendEventResult` |
| `get_event(id_or_name)` | `GET /events/{id}` | `EventDefinition` |
| `update_event(id_or_name, &UpdateEvent)` | `PATCH /events/{id}` | `ObjectRef` |
| `delete_event(id_or_name)` | `DELETE /events/{id}` | `Deleted` |

`send_event` takes exactly one of `contact_id`, `email` or `segment_id`; set `create_contact: Some(true)` with `email` to create an unknown contact.

```rust
client.create_event(&CreateEvent {
    name: "plan_upgraded".into(),
    schema: Some(json!({"plan": "string", "seats": "number"})),
}).await?;

client.send_event(&SendEvent {
    event: "plan_upgraded".into(),
    email: Some("jane@example.com".into()),
    payload: Some(json!({"plan": "pro", "seats": 5})),
    ..Default::default()
}).await?;
```

### Broadcasts

| Method | Route | Returns |
|---|---|---|
| `list_broadcasts(&ListBroadcastsParams)` | `GET /broadcasts` | `List<BroadcastSummary>` |
| `create_broadcast(&CreateBroadcast)` | `POST /broadcasts` | `ObjectRef` |
| `get_broadcast_metrics(&BroadcastMetricsParams)` | `GET /broadcasts/metrics` | `Metrics` |
| `get_broadcast(id)` | `GET /broadcasts/{id}` | `Broadcast` |
| `update_broadcast(id, &UpdateBroadcast)` | `PATCH /broadcasts/{id}` | `ObjectRef` |
| `delete_broadcast(id)` | `DELETE /broadcasts/{id}` | `Deleted` |
| `duplicate_broadcast(id)` | `POST /broadcasts/{id}/duplicate` | `ObjectRef` |
| `get_broadcast_audience(id)` | `GET /broadcasts/{id}/audience` | `BroadcastAudience` |
| `preview_broadcast(id, &PreviewBroadcast)` | `POST /broadcasts/{id}/preview` | `RenderedEmail` |
| `test_broadcast(id, &TestBroadcast)` | `POST /broadcasts/{id}/test` | `TestSendResult` |
| `send_broadcast(id, &SendBroadcast)` | `POST /broadcasts/{id}/send` | `BroadcastStatusResult` |
| `cancel_broadcast(id)` | `POST /broadcasts/{id}/cancel` | `BroadcastStatusResult` |
| `list_broadcast_recipients(id, recipient_type, &ListBroadcastRecipientsParams)` | `GET /broadcasts/{id}/recipients` | `List<BroadcastRecipient>` |
| `list_broadcast_clicked_links(id, &ListParams)` | `GET /broadcasts/{id}/clicked-links` | `List<ClickedLink>` |

A new broadcast is always a draft. Check the audience, then send with the count you approved; `scheduled_at` takes an RFC 3339 time or `in <n> <unit>`. `list_broadcast_recipients` takes the required recipient `type` (`sent`, `delivered`, `opened`, `clicked`, `bounced`, …) as its own argument; an empty string is rejected with `PauboxError::Validation`. Optional filters (`email`, `bounce_type`, `url`) and paging go in `ListBroadcastRecipientsParams`.

```rust
let draft = client.create_broadcast(&CreateBroadcast {
    segment_id: segment_id.into(),
    topic_id: Some(topic_id.into()),
    from: "news@example.com".into(),
    subject: "What is new in October".into(),
    template_id: Some("october-update".into()),
    ..Default::default()
}).await?;

let audience = client.get_broadcast_audience(&draft.id).await?;
client.send_broadcast(&draft.id, &SendBroadcast {
    scheduled_at: Some("in 2 hours".into()),
    expected_recipients_count: Some(audience.recipients_count),
}).await?;

let metrics = client.get_broadcast_metrics(&BroadcastMetricsParams {
    broadcast_id: vec![draft.id.clone()],
    metrics: vec!["delivered".into(), "opened".into()],
    ..Default::default()
}).await?;
```

### Automations

| Method | Route | Returns |
|---|---|---|
| `list_automations(&ListAutomationsParams)` | `GET /automations` | `List<AutomationSummary>` |
| `create_automation(&CreateAutomation)` | `POST /automations` | `ObjectRef` |
| `get_automation_metrics(&AutomationMetricsParams)` | `GET /automations/metrics` | `Metrics` |
| `get_automation(id)` | `GET /automations/{id}` | `Automation` |
| `update_automation(id, &UpdateAutomation)` | `PATCH /automations/{id}` | `ObjectRef` |
| `delete_automation(id)` | `DELETE /automations/{id}` | `Deleted` |
| `duplicate_automation(id)` | `POST /automations/{id}/duplicate` | `ObjectRef` |
| `stop_automation(id, &StopAutomation)` | `POST /automations/{id}/stop` | `AutomationStatusResult` |
| `list_automation_runs(id, &ListAutomationRunsParams)` | `GET /automations/{id}/runs` | `List<AutomationRunSummary>` |
| `get_automation_run(id, run_id)` | `GET /automations/{id}/runs/{run_id}` | `AutomationRun` |

Automations are created `disabled`; enable one with `update_automation(id, &UpdateAutomation { status: Some("enabled".into()), ..Default::default() })`.

```rust
let automation = client.create_automation(&CreateAutomation {
    name: "Upgrade follow-up".into(),
    steps: Some(vec![
        json!({"key": "start", "type": "trigger", "config": {"event_name": "plan_upgraded"}}),
        json!({"key": "wait", "type": "delay", "config": {"duration": "1 day"}}),
    ]),
    connections: Some(vec![json!({"from": "start", "to": "wait", "type": "default"})]),
    ..Default::default()
}).await?;
```

### Exports

| Method | Route | Returns |
|---|---|---|
| `list_exports(&ListParams)` | `GET /exports` | `List<Export>` |
| `create_export(&CreateExport)` | `POST /exports` | `Export` |
| `get_export(id)` | `GET /exports/{id}` | `Export` |

Poll `get_export` until `status` is `completed`, then download `download_url` (valid 15 minutes; each read issues a new link).

```rust
let export = client.create_export(&CreateExport {
    export_type: "contacts".into(),
    segment_id: Some(segment_id.into()),
    ..Default::default()
}).await?;
```

### Audit log

| Method | Route | Returns |
|---|---|---|
| `list_audit_log(&ListAuditLogParams)` | `GET /audit-log` | `List<AuditEntry>` |

Filters: `actor_type`, `actor_id`, `action`, `resource_type`, `resource_id`, `resource_name`, `start_date`, `end_date`, plus paging.

```rust
let entries = client.list_audit_log(&ListAuditLogParams {
    action: Some("broadcast.scheduled".into()),
    start_date: Some("2026-10-01".into()),
    limit: Some(50),
    ..Default::default()
}).await?;
```

### Settings

| Method | Route | Returns |
|---|---|---|
| `get_settings()` | `GET /settings` | `Settings` |
| `update_settings(&UpdateSettings)` | `PATCH /settings` | `Settings` |

Sending a broadcast or enabling an automation needs `business.physical_address` set.

```rust
client.update_settings(&UpdateSettings {
    business: Some(UpdateBusinessSettings {
        company_name: Some(Some("Example Health".into())),
        physical_address: Some(Some("1 Main St, San Francisco, CA 94105".into())),
    }),
    ..Default::default()
}).await?;
```

### Templates and template folders

| Method | Route | Returns |
|---|---|---|
| `list_templates(&ListTemplatesParams)` | `GET /templates` | `List<TemplateSummary>` |
| `create_template(&CreateTemplate)` | `POST /templates` | `Template` |
| `get_template(id_or_alias)` | `GET /templates/{template}` | `Template` |
| `update_template(id_or_alias, &UpdateTemplate)` | `PATCH /templates/{template}` | `Template` |
| `delete_template(id_or_alias)` | `DELETE /templates/{template}` | `Deleted` |
| `publish_template(id_or_alias)` | `POST /templates/{template}/publish` | `Template` |
| `duplicate_template(id_or_alias)` | `POST /templates/{template}/duplicate` | `Template` |
| `render_template(id_or_alias, &RenderTemplate)` | `POST /templates/{template}/render` | `RenderedTemplate` |
| `revert_template(id_or_alias, version_id)` | `POST /templates/{template}/revert` | `Template` |
| `list_template_versions(id_or_alias, &ListParams)` | `GET /templates/{template}/versions` | `List<TemplateVersionSummary>` |
| `get_template_version(id_or_alias, version_id)` | `GET /templates/{template}/versions/{version_id}` | `TemplateVersion` |
| `list_template_folders(&ListParams)` | `GET /template-folders` | `List<TemplateFolder>` |
| `create_template_folder(name)` | `POST /template-folders` | `TemplateFolder` |
| `get_template_folder(id)` | `GET /template-folders/{id}` | `TemplateFolder` |
| `update_template_folder(id, name)` | `PATCH /template-folders/{id}` | `TemplateFolder` |
| `delete_template_folder(id)` | `DELETE /template-folders/{id}` | `Deleted` |

```rust
let template = client.create_template(&CreateTemplate {
    name: "Welcome".into(),
    alias: Some("welcome".into()),
    subject: Some("Welcome, {{name}}".into()),
    html: "<p>Hi {{name}}</p>".into(),
    ..Default::default()
}).await?;
client.publish_template("welcome").await?;
let rendered = client.render_template("welcome", &RenderTemplate {
    variables: Some(json!({"name": "Jane"})),
    ..Default::default()
}).await?;
```

### Suppressions

| Method | Route | Returns |
|---|---|---|
| `list_suppressions(&ListSuppressionsParams)` | `GET /suppressions` | `List<Suppression>` |
| `create_suppression(&CreateSuppression)` | `POST /suppressions` | `Suppression` |
| `get_suppression(id_or_email)` | `GET /suppressions/{suppression}` | `Suppression` |
| `delete_suppression(id_or_email)` | `DELETE /suppressions/{suppression}` | `Deleted` |
| `add_suppressions(emails: &[&str])` | `POST /suppressions/batch/add` | `Vec<ObjectRef>` |
| `remove_suppressions(&RemoveSuppressions)` | `POST /suppressions/batch/remove` | `Vec<Deleted>` |

The batch calls take 1–100 entries. `RemoveSuppressions` is `Emails(Vec<String>)` or `Ids(Vec<String>)`.

```rust
client.add_suppressions(&["a@example.com", "b@example.com"]).await?;
client.remove_suppressions(&RemoveSuppressions::Emails(vec!["a@example.com".into()])).await?;
```

### Not covered

- Brands (`/brands`) are not published at the public base URL, so there are no brand methods and no `brand_id` fields.
- The unsubscribe-page logo upload (`PUT`/`DELETE /settings/unsubscribe_page/logo`) is not available yet.
- The single-call `multipart/form-data` variant of `POST /contacts/imports` is not wrapped; use the presigned-upload flow above.

---

## `PauboxError`

| Variant | Description |
|---------|-------------|
| `Http { status: u16, body: String }` | Non-2xx HTTP response. For marketing resources `body` is `"name: message"` from the API's error body. |
| `Auth(String)` | HTTP 401 — invalid or missing credentials. For marketing resources the string is `"name: message"` or `"title: details"`. |
| `Request(reqwest::Error)` | Network or TLS failure |
| `Deserialize(serde_json::Error)` | Response body could not be parsed |
| `Url(url::ParseError)` | URL construction failed |
| `EnvVar(String)` | Required environment variable is absent or empty |
| `Validation(String)` | Argument validation failed before any network call |

### Error handling pattern

```rust
use paubox::PauboxError;

match client.send_message(&msg).await {
    Ok(resp) => println!("Sent: {}", resp.source_tracking_id),
    Err(PauboxError::Auth(detail)) => {
        eprintln!("Authentication failed: {detail}");
    }
    Err(PauboxError::Http { status, body }) => {
        eprintln!("API error {status}: {body}");
    }
    Err(PauboxError::Validation(msg)) => {
        eprintln!("Invalid request: {msg}");
    }
    Err(e) => eprintln!("Unexpected error: {e}"),
}
```

---

## `WebhooksClient`

Manages webhook subscriptions: which URL Paubox notifies, for which events.

Behind the `webhooks` cargo feature (on by default).

Authenticates with a **scoped API key** sent as `Authorization: Bearer <key>` — the same scheme as Forms, and a different one from the Email API's `Token token=`. Every endpoint is authenticated, so unlike `FormsClient` there is no keyless mode.

Which events a key may subscribe to is decided by its scopes: an event it is not scoped for is refused with `403`, an unrecognised one with `422`.

**Available events**

| Event | Fires when |
| --- | --- |
| `forms.submission.created` | A form submission is received |
| `api_mail_log_delivered` | An Email API message is delivered |
| `api_mail_log_opened` | A delivered message is opened |
| `api_mail_log_temporary_failure` | Delivery fails temporarily |
| `api_mail_log_permanent_failure` | Delivery fails permanently |
| `email.inbound.received` | Inbound mail is received |

The four Email API events keep their legacy `api_mail_log_` names, so a receiver written
against the old Email API webhooks keeps working unchanged. Note these are the names on
the wire: `delivered` or `failed` on their own are rejected as unknown.

The SDK does not check these names. The catalog lives in the service, so an event added
later works here without upgrading the SDK.

> **Breaking change in 2.0.** These five methods previously hung off `PauboxClient`, targeted the legacy Email API at `/v1/email/webhook_endpoints`, and took **`i64`** ids. They now live on `WebhooksClient`, target the webhooks service, and take **UUID `&str`** ids. `WebhookEndpoint` changed shape with the service: `active: Option<bool>` became `status: String`, and `signing_key`/`api_key` are gone. The module also moved from the `email` feature to its own `webhooks` feature, because the service carries Forms events too and is no longer email-specific.

### Constructors

```rust
WebhooksClient::new(api_key: impl Into<String>) -> Self
WebhooksClient::with_base_url(api_key: impl Into<String>, base_url: Url) -> Self
WebhooksClient::with_http(api_key: impl Into<String>, http: reqwest::Client) -> Self
```

`with_base_url` is for tests pointing at a mock server; `with_http` reuses an existing connection pool.

### `list_webhook_endpoints(&ListWebhookEndpointsParams) -> Result<WebhookEndpointList, PauboxError>`

Lists the endpoints this key can act on. Endpoints carrying an event the key is not scoped for are filtered out by the service.

`WebhookEndpointList { data: Vec<WebhookEndpoint>, page_info: PageInfo }`.

**`page_info.count` is the total number of matching endpoints, not the length of the returned page.**

### `create_webhook_endpoint(target_url: &str, events: &[&str]) -> Result<CreatedWebhookEndpoint, PauboxError>`

Subscribes a URL to one or more events. `target_url` must be an `https` URL resolving to a publicly routable address.

```rust
let created = client
    .create_webhook_endpoint("https://hooks.example.com/paubox", &["forms.submission.created"])
    .await?;
println!("{}", created.signing_secret); // persist this now
```

`signing_secret` is returned **only here** — it is absent from `get_webhook_endpoint` and `list_webhook_endpoints`. A lost secret means replacing the endpoint.

Event names are **not** validated client-side: the catalog is owned by the service and grows without a crate release.

### `get_webhook_endpoint(id: &str) -> Result<WebhookEndpoint, PauboxError>`

A malformed UUID and another tenant's id both return `404` with the same message — the service gives no existence oracle. A non-UUID `id` returns `PauboxError::Validation` before any request.

### `update_webhook_endpoint(id: &str, changes: UpdateWebhookEndpoint) -> Result<WebhookEndpoint, PauboxError>`

Partial update — only the fields set on `changes` are sent, so an update that moves `target_url` leaves `events` and `status` untouched.

```rust
client.update_webhook_endpoint(&id, UpdateWebhookEndpoint {
    status: Some("disabled".to_string()),
    ..Default::default()
}).await?;
```

### `delete_webhook_endpoint(id: &str) -> Result<(), PauboxError>`

Deletes the endpoint, stopping every event on it. The service answers `204` with no body.

### Webhook types

| Type | Notes |
|---|---|
| `WebhookEndpoint` | `id` (UUID `String`), `target_url`, `status` (`"active"`/`"disabled"`), `events`, `created_at`, `updated_at`. Timestamps are RFC 3339 with microsecond precision and a `+00:00` offset, kept as `String`. |
| `CreatedWebhookEndpoint` | Flattens `WebhookEndpoint` and adds `signing_secret`. |
| `UpdateWebhookEndpoint` | `target_url`, `status`, `events` — all `Option`, all skipped when `None`. |
| `WebhookEndpointList` | `data` plus `page_info`. |
| `ListWebhookEndpointsParams` | `page`, `items` — both `Option<u32>`. |

### Webhook errors

Failures carry the service's own `{"message": ...}` rather than an opaque status: `401` maps to `PauboxError::Auth`, everything else to `PauboxError::Http { status, body }` with `body` holding that message. Local id validation returns `PauboxError::Validation`.

Note a duplicate `target_url` is **`422`, not `409`**.
