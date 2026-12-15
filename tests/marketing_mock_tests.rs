use paubox::marketing::*;
use paubox::{PauboxClient, PauboxError};
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CONTACT_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b";
const SEGMENT_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5c";
const TOPIC_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5d";
const BROADCAST_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5e";
const AUTOMATION_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5f";
const RUN_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a60";
const IMPORT_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a61";
const EXPORT_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a62";
const TEMPLATE_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a63";
const VERSION_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a64";
const FOLDER_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a65";
const SUPPRESSION_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a66";
const PROPERTY_ID: &str = "0190a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a67";
const TS: &str = "2026-12-15T10:00:00Z";

async fn make_client(server: &MockServer) -> PauboxClient {
    let base_url = url::Url::parse(&format!("{}/v1/email/", server.uri())).unwrap();
    PauboxClient::builder()
        .api_key("test-key")
        .base_url(base_url)
        .build()
        .unwrap()
}

fn list(data: serde_json::Value, has_more: bool) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "object": "list",
        "has_more": has_more,
        "data": data
    }))
}

fn object_ref(object: &str, id: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"object": object, "id": id}))
}

fn deleted(object: &str, id: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({"object": object, "id": id, "deleted": true}))
}

fn contact_summary_json() -> serde_json::Value {
    json!({
        "object": "contact",
        "id": CONTACT_ID,
        "email": "jane@example.com",
        "first_name": "Jane",
        "last_name": null,
        "unsubscribed": false,
        "created_at": TS,
        "deleted_at": null,
        "restorable_until": null
    })
}

fn template_json() -> serde_json::Value {
    json!({
        "object": "template",
        "id": TEMPLATE_ID,
        "name": "Welcome",
        "alias": "welcome",
        "status": "published",
        "has_unpublished_changes": false,
        "has_unpublished_versions": false,
        "current_version": 2,
        "current_version_id": VERSION_ID,
        "published_at": TS,
        "created_at": TS,
        "updated_at": TS,
        "folder_id": null,
        "subject": "Hi {{name}}",
        "from": null,
        "reply_to": null,
        "html": "<p>Hi</p>",
        "text": null,
        "preview_text": null,
        "editor_json": null,
        "variables": [{"key": "name", "type": "string", "fallback_value": "there"}]
    })
}

fn suppression_json() -> serde_json::Value {
    json!({
        "object": "suppression",
        "id": SUPPRESSION_ID,
        "email": "bounced@example.com",
        "origin": "manual",
        "source_id": null,
        "reason": "manual",
        "source": "api",
        "created_at": TS,
        "updated_at": TS
    })
}

#[tokio::test]
async fn list_contacts_sends_paging_and_filters_and_parses_the_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/contacts"))
        .and(header("Authorization", "Token token=test-key"))
        .and(query_param("limit", "100"))
        .and(query_param("after", CONTACT_ID))
        .and(query_param("segment_id", SEGMENT_ID))
        .and(query_param("status", "subscribed,deleted"))
        .and(query_param_is_missing("before"))
        .and(query_param_is_missing("search"))
        .respond_with(list(json!([contact_summary_json()]), true))
        .mount(&server)
        .await;

    let page = make_client(&server)
        .await
        .list_contacts(&ListContactsParams {
            segment_id: Some(SEGMENT_ID.into()),
            status: vec!["subscribed".into(), "deleted".into()],
            limit: Some(100),
            after: Some(CONTACT_ID.into()),
            ..Default::default()
        })
        .await
        .unwrap();

    assert_eq!(page.object, "list");
    assert!(page.has_more);
    assert_eq!(page.data.len(), 1);
    assert_eq!(page.data[0].email, "jane@example.com");
    assert_eq!(page.data[0].last_name, None);
}

#[tokio::test]
async fn list_without_params_sends_no_query_string() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/topics"))
        .and(query_param_is_missing("limit"))
        .respond_with(list(json!([]), false))
        .mount(&server)
        .await;

    let page = make_client(&server)
        .await
        .list_topics(&ListParams::default())
        .await
        .unwrap();

    assert!(!page.has_more);
    assert!(page.data.is_empty());
    let received = server.received_requests().await.unwrap();
    assert_eq!(received[0].url.query(), None);
}

#[tokio::test]
async fn contact_crud_by_email_and_id() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/email/contacts"))
        .and(body_json(json!({
            "email": "jane@example.com",
            "first_name": "Jane",
            "properties": {"plan": "pro"}
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "object": "contact", "id": CONTACT_ID, "restored": false
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v1/email/contacts/jane@example.com"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "contact",
            "id": CONTACT_ID,
            "email": "jane@example.com",
            "first_name": "Jane",
            "last_name": "Doe",
            "unsubscribed": false,
            "created_at": TS,
            "updated_at": TS,
            "properties": {"plan": {"value": "pro", "type": "string"}}
        })))
        .mount(&server)
        .await;

    Mock::given(method("PATCH"))
        .and(path(format!("/v1/email/contacts/{CONTACT_ID}")))
        .and(body_json(
            json!({"last_name": null, "properties": {"plan": null}}),
        ))
        .respond_with(object_ref("contact", CONTACT_ID))
        .mount(&server)
        .await;

    Mock::given(method("DELETE"))
        .and(path(format!("/v1/email/contacts/{CONTACT_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "contact", "id": CONTACT_ID, "deleted": true, "restorable_until": TS
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path(format!("/v1/email/contacts/{CONTACT_ID}/restore")))
        .respond_with(object_ref("contact", CONTACT_ID))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let created = client
        .create_contact(&CreateContact {
            email: "jane@example.com".into(),
            first_name: Some("Jane".into()),
            properties: Some([("plan".to_string(), json!("pro"))].into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.id, CONTACT_ID);
    assert!(!created.restored);

    let contact = client.get_contact("jane@example.com").await.unwrap();
    assert_eq!(contact.properties["plan"].value, json!("pro"));
    assert_eq!(contact.properties["plan"].value_type, "string");

    let updated = client
        .update_contact(
            CONTACT_ID,
            &UpdateContact {
                last_name: Some(None),
                properties: Some([("plan".to_string(), serde_json::Value::Null)].into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.object, "contact");

    let gone = client.delete_contact(CONTACT_ID).await.unwrap();
    assert!(gone.deleted);
    assert_eq!(gone.restorable_until.as_deref(), Some(TS));

    let restored = client.restore_contact(CONTACT_ID).await.unwrap();
    assert_eq!(restored.id, CONTACT_ID);
}

#[tokio::test]
async fn contact_segments_topics_and_history() {
    let server = MockServer::start().await;
    let base = format!("/v1/email/contacts/{CONTACT_ID}");

    Mock::given(method("GET"))
        .and(path(format!("{base}/segments")))
        .and(query_param("limit", "5"))
        .respond_with(list(
            json!([{"id": SEGMENT_ID, "name": "VIP", "type": "static", "created_at": TS}]),
            false,
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/segments/{SEGMENT_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": SEGMENT_ID})))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("{base}/segments/{SEGMENT_ID}")))
        .respond_with(deleted("contact_segment", SEGMENT_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/topics")))
        .respond_with(list(
            json!([{"id": TOPIC_ID, "name": "News", "description": null, "subscription": "opt_in"}]),
            false,
        ))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("{base}/topics")))
        .and(body_json(
            json!({"topics": [{"id": TOPIC_ID, "subscription": "opt_out"}]}),
        ))
        .respond_with(object_ref("contact_topics", CONTACT_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/activity")))
        .and(query_param("type", "email.opened"))
        .respond_with(list(
            json!([{"id": RUN_ID, "type": "email.opened", "occurred_at": TS, "data": {"broadcast_id": BROADCAST_ID}}]),
            false,
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/engagement")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "contact_engagement", "contact_id": CONTACT_ID, "window_days": 90,
            "delivered": 10, "opened": 5, "clicked": 2, "open_rate": 0.5, "click_rate": 0.2,
            "last_opened_at": TS, "last_clicked_at": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/consent-history")))
        .respond_with(list(
            json!([{"id": RUN_ID, "occurred_at": TS, "scope": "topic", "topic_id": TOPIC_ID,
                    "action": "opted_out", "source": {"type": "api_key", "id": null}}]),
            false,
        ))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let segments = client
        .list_contact_segments(
            CONTACT_ID,
            &ListParams {
                limit: Some(5),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(segments.data[0].segment_type, "static");

    let added = client
        .add_contact_to_segment(CONTACT_ID, SEGMENT_ID)
        .await
        .unwrap();
    assert_eq!(added.id, SEGMENT_ID);

    let removed = client
        .remove_contact_from_segment(CONTACT_ID, SEGMENT_ID)
        .await
        .unwrap();
    assert_eq!(removed.object, "contact_segment");
    assert!(removed.deleted);

    let topics = client
        .list_contact_topics(CONTACT_ID, &ListParams::default())
        .await
        .unwrap();
    assert_eq!(topics.data[0].subscription, "opt_in");

    client
        .update_contact_topics(
            CONTACT_ID,
            &UpdateContactTopics {
                topics: vec![TopicSubscriptionInput {
                    id: TOPIC_ID.into(),
                    subscription: "opt_out".into(),
                }],
            },
        )
        .await
        .unwrap();

    let activity = client
        .list_contact_activity(
            CONTACT_ID,
            &ListContactActivityParams {
                activity_type: Some("email.opened".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(activity.data[0].data["broadcast_id"], BROADCAST_ID);

    let engagement = client.get_contact_engagement(CONTACT_ID).await.unwrap();
    assert_eq!(engagement.delivered, 10);
    assert_eq!(engagement.last_clicked_at, None);

    let history = client
        .list_contact_consent_history(CONTACT_ID, &ListParams::default())
        .await
        .unwrap();
    assert_eq!(history.data[0].source.source_type, "api_key");
}

#[tokio::test]
async fn contact_properties_crud() {
    let server = MockServer::start().await;
    let property = json!({
        "object": "contact_property", "id": PROPERTY_ID, "key": "plan", "label": "Plan",
        "type": "string", "fallback_value": "free", "created_at": TS
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/contact-properties"))
        .respond_with(list(json!([property.clone()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/contact-properties"))
        .and(body_json(
            json!({"key": "plan", "type": "string", "fallback_value": "free"}),
        ))
        .respond_with(object_ref("contact_property", PROPERTY_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/contact-properties/{PROPERTY_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(property))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/v1/email/contact-properties/{PROPERTY_ID}")))
        .and(body_json(json!({"label": null})))
        .respond_with(object_ref("contact_property", PROPERTY_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/v1/email/contact-properties/{PROPERTY_ID}")))
        .respond_with(deleted("contact_property", PROPERTY_ID))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let all = client
        .list_contact_properties(&ListParams::default())
        .await
        .unwrap();
    assert_eq!(all.data[0].property_type, "string");

    client
        .create_contact_property(&CreateContactProperty {
            key: "plan".into(),
            property_type: "string".into(),
            fallback_value: Some(json!("free")),
            ..Default::default()
        })
        .await
        .unwrap();

    let one = client.get_contact_property(PROPERTY_ID).await.unwrap();
    assert_eq!(one.fallback_value, Some(json!("free")));

    client
        .update_contact_property(
            PROPERTY_ID,
            &UpdateContactProperty {
                label: Some(None),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let gone = client.delete_contact_property(PROPERTY_ID).await.unwrap();
    assert_eq!(gone.id, PROPERTY_ID);
    assert!(gone.deleted);
}

#[tokio::test]
async fn contact_import_lifecycle() {
    let server = MockServer::start().await;
    let import = json!({
        "object": "contact_import", "id": IMPORT_ID, "status": "awaiting_upload",
        "file_name": "contacts.csv", "on_conflict": "upsert", "column_map": null,
        "segments": [], "topics": [], "trigger_automations": false,
        "counts": {"total": 0, "created": 0, "updated": 0, "skipped": 0, "failed": 0},
        "failed_rows_url": null, "failure_reason": null,
        "upload": {"url": "https://s3.example.test/put", "method": "PUT",
                   "headers": {"Content-Type": "text/csv"}, "expires_at": TS},
        "created_at": TS, "started_at": null, "completed_at": null
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/contacts/imports"))
        .and(query_param("status", "completed"))
        .respond_with(list(json!([import.clone()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/contacts/imports"))
        .and(body_json(json!({
            "file_name": "contacts.csv", "content_type": "text/csv", "size_bytes": 48213
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(import.clone()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/contacts/imports/{IMPORT_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(import.clone()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/v1/email/contacts/imports/{IMPORT_ID}/preview"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "contact_import_preview", "id": IMPORT_ID, "delimiter": ",",
            "headers": ["Email", "Plan"], "sample": [["jane@example.com", "pro"]],
            "suggested_column_map": {"email": "Email", "properties": {"plan": {"column": "Plan"}}}
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!(
            "/v1/email/contacts/imports/{IMPORT_ID}/start"
        )))
        .and(body_json(json!({
            "column_map": {"email": "Email", "properties": {"plan": {"column": "Plan"}}},
            "on_conflict": "upsert"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(import))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client
        .list_contact_imports(&ListContactImportsParams {
            status: Some("completed".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    let created = client
        .create_contact_import(&CreateContactImport {
            file_name: "contacts.csv".into(),
            content_type: "text/csv".into(),
            size_bytes: 48213,
        })
        .await
        .unwrap();
    let upload = created.upload.unwrap();
    assert_eq!(upload.method, "PUT");
    assert_eq!(upload.headers["Content-Type"], "text/csv");

    client.get_contact_import(IMPORT_ID).await.unwrap();

    let preview = client.preview_contact_import(IMPORT_ID).await.unwrap();
    assert_eq!(preview.headers, vec!["Email", "Plan"]);
    assert_eq!(
        preview.suggested_column_map.properties["plan"].column,
        "Plan"
    );

    client
        .start_contact_import(
            IMPORT_ID,
            &StartContactImport {
                column_map: preview.suggested_column_map,
                on_conflict: Some("upsert".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn segments_including_metrics_and_forms() {
    let server = MockServer::start().await;
    let filter = json!({"type": "rule", "field": "contact.properties.plan", "operator": "eq", "value": "pro"});
    let segment = json!({
        "object": "segment", "id": SEGMENT_ID, "name": "Pro plan", "type": "dynamic",
        "filter": filter.clone(), "created_at": TS, "updated_at": TS,
        "forms": [{"form_id": "form-123", "created_at": TS}]
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/segments"))
        .and(query_param("type", "dynamic"))
        .respond_with(list(json!([segment.clone()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/segments"))
        .and(body_json(
            json!({"name": "Pro plan", "filter": filter.clone()}),
        ))
        .respond_with(object_ref("segment", SEGMENT_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/segments/preview"))
        .and(body_json(json!({"filter": filter.clone()})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "segment_preview", "contacts_count": 1, "sample": [contact_summary_json()]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/segments/metrics"))
        .and(query_param("metrics", "all_contacts,subscribers"))
        .and(query_param("dimensions", "segment"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "metrics", "metrics": ["all_contacts", "subscribers"],
            "dimensions": ["segment"], "totals": {"all_contacts": 3, "subscribers": 2},
            "data": [{"id": SEGMENT_ID, "name": "Pro plan", "all_contacts": 3, "subscribers": 2}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/segments/{SEGMENT_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(segment))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/v1/email/segments/{SEGMENT_ID}")))
        .and(body_json(json!({"filter": null})))
        .respond_with(object_ref("segment", SEGMENT_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/v1/email/segments/{SEGMENT_ID}")))
        .respond_with(deleted("segment", SEGMENT_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/segments/{SEGMENT_ID}/contacts")))
        .and(query_param("before", CONTACT_ID))
        .respond_with(list(json!([contact_summary_json()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("/v1/email/segments/{SEGMENT_ID}/forms")))
        .and(body_json(json!({"form_id": "form-123"})))
        .respond_with(object_ref("segment", SEGMENT_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!(
            "/v1/email/segments/{SEGMENT_ID}/forms/form-123"
        )))
        .respond_with(object_ref("segment", SEGMENT_ID))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client
        .list_segments(&ListSegmentsParams {
            segment_type: Some("dynamic".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    client
        .create_segment(&CreateSegment {
            name: "Pro plan".into(),
            filter: Some(filter.clone()),
        })
        .await
        .unwrap();

    let preview = client.preview_segment(&filter).await.unwrap();
    assert_eq!(preview.contacts_count, 1);

    let metrics = client
        .get_segment_metrics(&SegmentMetricsParams {
            metrics: vec!["all_contacts".into(), "subscribers".into()],
            dimensions: vec!["segment".into()],
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(metrics.totals["subscribers"], json!(2));
    assert_eq!(metrics.data.len(), 1);

    let segment = client.get_segment(SEGMENT_ID).await.unwrap();
    assert_eq!(segment.forms[0].form_id, "form-123");

    client
        .update_segment(
            SEGMENT_ID,
            &UpdateSegment {
                filter: Some(serde_json::Value::Null),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(client.delete_segment(SEGMENT_ID).await.unwrap().deleted);

    client
        .list_segment_contacts(
            SEGMENT_ID,
            &ListParams {
                before: Some(CONTACT_ID.into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let linked = client
        .link_segment_form(SEGMENT_ID, "form-123")
        .await
        .unwrap();
    assert_eq!(linked.object, "segment");
    client
        .unlink_segment_form(SEGMENT_ID, "form-123")
        .await
        .unwrap();
}

#[tokio::test]
async fn topics_crud() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/email/topics"))
        .and(body_json(json!({
            "name": "Product news", "default_subscription": "opt_in", "visibility": "public"
        })))
        .respond_with(object_ref("topic", TOPIC_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/topics/{TOPIC_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "topic", "id": TOPIC_ID, "name": "Product news", "description": null,
            "default_subscription": "opt_in", "visibility": "public", "created_at": TS
        })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/v1/email/topics/{TOPIC_ID}")))
        .and(body_json(json!({"description": "Monthly"})))
        .respond_with(object_ref("topic", TOPIC_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/v1/email/topics/{TOPIC_ID}")))
        .respond_with(deleted("topic", TOPIC_ID))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let created = client
        .create_topic(&CreateTopic {
            name: "Product news".into(),
            default_subscription: "opt_in".into(),
            visibility: Some("public".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.object, "topic");

    let topic = client.get_topic(TOPIC_ID).await.unwrap();
    assert_eq!(topic.visibility, "public");

    client
        .update_topic(
            TOPIC_ID,
            &UpdateTopic {
                description: Some(Some("Monthly".into())),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(client.delete_topic(TOPIC_ID).await.unwrap().deleted);
}

#[tokio::test]
async fn events_definitions_and_send() {
    let server = MockServer::start().await;
    let definition = json!({
        "object": "event", "id": RUN_ID, "name": "plan_upgraded",
        "schema": {"plan": "string"}, "system": false, "created_at": TS, "updated_at": TS
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/events"))
        .and(query_param("system", "false"))
        .and(query_param("search", "plan"))
        .respond_with(list(json!([definition.clone()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/events"))
        .and(body_json(
            json!({"name": "plan_upgraded", "schema": {"plan": "string"}}),
        ))
        .respond_with(object_ref("event", RUN_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/events/send"))
        .and(body_json(json!({
            "event": "plan_upgraded", "email": "jane@example.com", "payload": {"plan": "pro"}
        })))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "object": "event", "event": "plan_upgraded", "contact_id": CONTACT_ID
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/events/plan_upgraded"))
        .respond_with(ResponseTemplate::new(200).set_body_json(definition))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/v1/email/events/plan_upgraded"))
        .and(body_json(
            json!({"schema": {"plan": "string", "seats": "number"}}),
        ))
        .respond_with(object_ref("event", RUN_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/email/events/plan_upgraded"))
        .respond_with(deleted("event", RUN_ID))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client
        .list_events(&ListEventsParams {
            system: Some(false),
            search: Some("plan".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    client
        .create_event(&CreateEvent {
            name: "plan_upgraded".into(),
            schema: Some(json!({"plan": "string"})),
        })
        .await
        .unwrap();

    let sent = client
        .send_event(&SendEvent {
            event: "plan_upgraded".into(),
            email: Some("jane@example.com".into()),
            payload: Some(json!({"plan": "pro"})),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(sent.contact_id.as_deref(), Some(CONTACT_ID));

    let event = client.get_event("plan_upgraded").await.unwrap();
    assert!(!event.system);

    client
        .update_event(
            "plan_upgraded",
            &UpdateEvent {
                schema: json!({"plan": "string", "seats": "number"}),
            },
        )
        .await
        .unwrap();
    assert!(client.delete_event("plan_upgraded").await.unwrap().deleted);
}

#[tokio::test]
async fn broadcasts_lifecycle() {
    let server = MockServer::start().await;
    let base = format!("/v1/email/broadcasts/{BROADCAST_ID}");

    Mock::given(method("GET"))
        .and(path("/v1/email/broadcasts"))
        .and(query_param("status", "draft"))
        .respond_with(list(
            json!([{"object": "broadcast", "id": BROADCAST_ID, "name": "Oct", "segment_id": SEGMENT_ID,
                    "topic_id": null, "status": "draft", "created_at": TS,
                    "scheduled_at": null, "sent_at": null}]),
            false,
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/broadcasts"))
        .and(body_json(json!({
            "segment_id": SEGMENT_ID, "from": "news@example.com", "subject": "October",
            "html": "<p>Hi</p>"
        })))
        .respond_with(object_ref("broadcast", BROADCAST_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/broadcasts/metrics"))
        .and(query_param("broadcast_id", BROADCAST_ID))
        .and(query_param("granularity", "daily"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "metrics", "start_date": TS, "end_date": TS, "granularity": "daily",
            "metrics": ["delivered"], "dimensions": [], "totals": {"delivered": 12}
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(base.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "broadcast", "id": BROADCAST_ID, "name": "Oct", "segment_id": SEGMENT_ID,
            "topic_id": null, "status": "draft", "created_at": TS, "from": "news@example.com",
            "reply_to": ["help@example.com"], "subject": "October", "html": "<p>Hi</p>",
            "text": null, "template_id": null, "recipients_count": null, "updated_at": TS
        })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(base.clone()))
        .and(body_json(json!({"subject": "November", "topic_id": null})))
        .respond_with(object_ref("broadcast", BROADCAST_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(base.clone()))
        .respond_with(deleted("broadcast", BROADCAST_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/duplicate")))
        .respond_with(
            ResponseTemplate::new(201)
                .set_body_json(json!({"object": "broadcast", "id": CONTACT_ID})),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/audience")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "broadcast_audience", "broadcast_id": BROADCAST_ID,
            "segment": {"id": SEGMENT_ID, "name": "Pro plan"}, "topic": null,
            "recipients_count": 1200, "excluded": {"unsubscribed": 3, "topic_opted_out": 1},
            "computed_at": TS
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/preview")))
        .and(body_json(json!({"contact_id": CONTACT_ID})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "rendered_email", "subject": "October", "html": "<p>Hi Jane</p>"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/test")))
        .and(body_json(json!({"to": ["qa@example.com"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list",
            "data": [{"to": "qa@example.com", "status": "staged", "message_id": "m-1"}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/send")))
        .and(body_json(
            json!({"scheduled_at": "in 2 hours", "expected_recipients_count": 1200}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "broadcast", "id": BROADCAST_ID, "status": "scheduled", "scheduled_at": TS
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/cancel")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "broadcast", "id": BROADCAST_ID, "status": "draft", "scheduled_at": null
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/recipients")))
        .and(query_param("type", "clicked"))
        .and(query_param("limit", "50"))
        .respond_with(list(
            json!([{"id": "r-1", "contact_id": CONTACT_ID, "email": "jane@example.com", "count": 2,
                    "clicked_links": [{"url": "https://example.com", "clicks": 2}],
                    "first_occurred_at": TS}]),
            true,
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/clicked-links")))
        .respond_with(list(
            json!([{"id": "l-1", "url": "https://example.com", "clicks": 4, "unique_clicks": 3}]),
            false,
        ))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client
        .list_broadcasts(&ListBroadcastsParams {
            status: Some("draft".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    client
        .create_broadcast(&CreateBroadcast {
            segment_id: SEGMENT_ID.into(),
            from: "news@example.com".into(),
            subject: "October".into(),
            html: Some("<p>Hi</p>".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    let metrics = client
        .get_broadcast_metrics(&BroadcastMetricsParams {
            granularity: Some("daily".into()),
            broadcast_id: vec![BROADCAST_ID.into()],
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(metrics.totals["delivered"], json!(12));

    let broadcast = client.get_broadcast(BROADCAST_ID).await.unwrap();
    assert_eq!(
        broadcast.reply_to,
        Some(vec!["help@example.com".to_string()])
    );

    client
        .update_broadcast(
            BROADCAST_ID,
            &UpdateBroadcast {
                subject: Some("November".into()),
                topic_id: Some(None),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(client.delete_broadcast(BROADCAST_ID).await.unwrap().deleted);

    let copy = client.duplicate_broadcast(BROADCAST_ID).await.unwrap();
    assert_eq!(copy.id, CONTACT_ID);

    let audience = client.get_broadcast_audience(BROADCAST_ID).await.unwrap();
    assert_eq!(audience.recipients_count, 1200);
    assert_eq!(audience.excluded.suppressed, None);

    let rendered = client
        .preview_broadcast(
            BROADCAST_ID,
            &PreviewBroadcast {
                contact_id: Some(CONTACT_ID.into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(rendered.html, "<p>Hi Jane</p>");

    let test = client
        .test_broadcast(
            BROADCAST_ID,
            &TestBroadcast {
                to: vec!["qa@example.com".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(test.data[0].status, "staged");

    let scheduled = client
        .send_broadcast(
            BROADCAST_ID,
            &SendBroadcast {
                scheduled_at: Some("in 2 hours".into()),
                expected_recipients_count: Some(1200),
            },
        )
        .await
        .unwrap();
    assert_eq!(scheduled.status, "scheduled");

    let canceled = client.cancel_broadcast(BROADCAST_ID).await.unwrap();
    assert_eq!(canceled.status, "draft");

    let recipients = client
        .list_broadcast_recipients(
            BROADCAST_ID,
            "clicked",
            &ListBroadcastRecipientsParams {
                limit: Some(50),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(recipients.has_more);
    assert_eq!(recipients.data[0].clicked_links[0].clicks, 2);

    let links = client
        .list_broadcast_clicked_links(BROADCAST_ID, &ListParams::default())
        .await
        .unwrap();
    assert_eq!(links.data[0].unique_clicks, 3);
}

#[tokio::test]
async fn automations_lifecycle() {
    let server = MockServer::start().await;
    let base = format!("/v1/email/automations/{AUTOMATION_ID}");
    let steps =
        json!([{"key": "start", "type": "trigger", "config": {"event_name": "plan_upgraded"}}]);

    Mock::given(method("GET"))
        .and(path("/v1/email/automations"))
        .and(query_param("status", "enabled"))
        .respond_with(list(
            json!([{"object": "automation", "id": AUTOMATION_ID, "name": "Follow-up",
                    "status": "enabled", "created_at": TS, "updated_at": TS}]),
            false,
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/automations"))
        .and(body_json(
            json!({"name": "Follow-up", "steps": steps.clone(), "connections": []}),
        ))
        .respond_with(object_ref("automation", AUTOMATION_ID))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/automations/metrics"))
        .and(query_param("automation_id", AUTOMATION_ID))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "metrics", "start_date": TS, "end_date": TS,
            "metrics": ["sent"], "dimensions": [], "totals": {"sent": 4}
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(base.clone()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "automation", "id": AUTOMATION_ID, "name": "Follow-up", "status": "disabled",
            "version": 3, "steps": steps.clone(), "connections": [], "created_at": TS, "updated_at": TS
        })))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(base.clone()))
        .and(body_json(json!({"status": "enabled"})))
        .respond_with(object_ref("automation", AUTOMATION_ID))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(base.clone()))
        .respond_with(deleted("automation", AUTOMATION_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/duplicate")))
        .respond_with(object_ref("automation", RUN_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path(format!("{base}/stop")))
        .and(body_json(json!({"cancel_runs": true})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "automation", "id": AUTOMATION_ID, "status": "disabled"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/runs")))
        .and(query_param("status", "running,failed"))
        .respond_with(list(
            json!([{"object": "automation_run", "id": RUN_ID, "status": "running",
                    "contact_id": CONTACT_ID, "automation_version": 3, "created_at": TS}]),
            false,
        ))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("{base}/runs/{RUN_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "automation_run", "id": RUN_ID, "status": "running",
            "contact_id": CONTACT_ID, "automation_version": 3, "created_at": TS,
            "steps": [{"key": "start", "type": "trigger", "status": "completed", "created_at": TS}]
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client
        .list_automations(&ListAutomationsParams {
            status: Some("enabled".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    client
        .create_automation(&CreateAutomation {
            name: "Follow-up".into(),
            steps: Some(serde_json::from_value(steps).unwrap()),
            connections: Some(vec![]),
            ..Default::default()
        })
        .await
        .unwrap();

    let metrics = client
        .get_automation_metrics(&AutomationMetricsParams {
            automation_id: vec![AUTOMATION_ID.into()],
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(metrics.totals["sent"], json!(4));

    let automation = client.get_automation(AUTOMATION_ID).await.unwrap();
    assert_eq!(automation.version, 3);
    assert_eq!(automation.steps[0]["type"], "trigger");

    client
        .update_automation(
            AUTOMATION_ID,
            &UpdateAutomation {
                status: Some("enabled".into()),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(
        client
            .delete_automation(AUTOMATION_ID)
            .await
            .unwrap()
            .deleted
    );
    client.duplicate_automation(AUTOMATION_ID).await.unwrap();

    let stopped = client
        .stop_automation(
            AUTOMATION_ID,
            &StopAutomation {
                cancel_runs: Some(true),
            },
        )
        .await
        .unwrap();
    assert_eq!(stopped.status, "disabled");

    let runs = client
        .list_automation_runs(
            AUTOMATION_ID,
            &ListAutomationRunsParams {
                status: vec!["running".into(), "failed".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(runs.data[0].automation_version, 3);

    let run = client
        .get_automation_run(AUTOMATION_ID, RUN_ID)
        .await
        .unwrap();
    assert_eq!(run.steps[0].step_type, "trigger");
}

#[tokio::test]
async fn exports_and_audit_log() {
    let server = MockServer::start().await;
    let export = json!({
        "object": "export", "id": EXPORT_ID, "type": "contacts", "layout": "standard",
        "status": "completed", "segment_id": SEGMENT_ID, "rows": 42,
        "download_url": "https://s3.example.test/x.csv", "created_at": TS
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/exports"))
        .respond_with(list(json!([export.clone()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/exports"))
        .and(body_json(
            json!({"type": "contacts", "segment_id": SEGMENT_ID}),
        ))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "object": "export", "id": EXPORT_ID, "type": "contacts", "layout": "standard",
            "status": "queued", "created_at": TS
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/exports/{EXPORT_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(export))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/audit-log"))
        .and(query_param("action", "broadcast.scheduled"))
        .and(query_param("start_date", "2026-10-01"))
        .and(query_param("limit", "50"))
        .respond_with(list(
            json!([{"object": "audit_entry", "id": RUN_ID, "occurred_at": TS,
                    "actor": {"type": "api_key", "id": "key-1", "name": null},
                    "action": "broadcast.scheduled",
                    "resource": {"type": "broadcast", "id": BROADCAST_ID, "name": "Oct"},
                    "ip": "203.0.113.5", "user_agent": null}]),
            false,
        ))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client.list_exports(&ListParams::default()).await.unwrap();
    let queued = client
        .create_export(&CreateExport {
            export_type: "contacts".into(),
            segment_id: Some(SEGMENT_ID.into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(queued.status, "queued");

    let done = client.get_export(EXPORT_ID).await.unwrap();
    assert_eq!(done.rows, Some(42));

    let log = client
        .list_audit_log(&ListAuditLogParams {
            action: Some("broadcast.scheduled".into()),
            start_date: Some("2026-10-01".into()),
            limit: Some(50),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(log.data[0].actor.actor_type, "api_key");
    assert_eq!(log.data[0].resource.id.as_deref(), Some(BROADCAST_ID));
}

#[tokio::test]
async fn settings_get_and_update() {
    let server = MockServer::start().await;
    let settings = json!({
        "object": "settings",
        "business": {"company_name": "Acme", "physical_address": "1 Main St"},
        "sending": {"default_from": null, "default_reply_to": null},
        "unsubscribe_page": {"logo_url": null, "primary_color": "#112233", "text_color": null,
                             "background_color": null, "title": null, "description": null},
        "auto_pause": {"enabled": true, "bounce_rate": 4.0, "complaint_rate": null},
        "updated_at": TS
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/settings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(settings.clone()))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/v1/email/settings"))
        .and(body_json(json!({
            "business": {"physical_address": "1 Main St"},
            "auto_pause": {"enabled": true, "complaint_rate": null}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(settings))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let current = client.get_settings().await.unwrap();
    assert_eq!(
        current.business.physical_address.as_deref(),
        Some("1 Main St")
    );
    assert!(current.auto_pause.enabled);

    let updated = client
        .update_settings(&UpdateSettings {
            business: Some(UpdateBusinessSettings {
                physical_address: Some(Some("1 Main St".into())),
                ..Default::default()
            }),
            auto_pause: Some(UpdateAutoPauseSettings {
                enabled: Some(true),
                complaint_rate: Some(None),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(updated.object, "settings");
}

#[tokio::test]
async fn templates_and_versions() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/templates"))
        .and(query_param("folder_id", FOLDER_ID))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "has_more": false, "data": [template_json()]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/templates"))
        .and(body_json(
            json!({"name": "Welcome", "html": "<p>Hi</p>", "alias": "welcome"}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(template_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/templates/welcome"))
        .respond_with(ResponseTemplate::new(200).set_body_json(template_json()))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/v1/email/templates/welcome"))
        .and(body_json(json!({"subject": "Hello", "folder_id": null})))
        .respond_with(ResponseTemplate::new(200).set_body_json(template_json()))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v1/email/templates/welcome"))
        .respond_with(deleted("template", TEMPLATE_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/templates/welcome/publish"))
        .respond_with(ResponseTemplate::new(200).set_body_json(template_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/templates/welcome/duplicate"))
        .respond_with(ResponseTemplate::new(201).set_body_json(template_json()))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/templates/welcome/render"))
        .and(body_json(
            json!({"variables": {"name": "Jane"}, "version": "draft"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "rendered_template", "subject": "Hi Jane", "from": null,
            "reply_to": null, "html": "<p>Hi Jane</p>", "text": "Hi Jane"
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/templates/welcome/revert"))
        .and(body_json(json!({"version_id": VERSION_ID})))
        .respond_with(ResponseTemplate::new(200).set_body_json(template_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/templates/welcome/versions"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "list", "has_more": false,
            "data": [{"object": "template_version", "id": VERSION_ID, "version": 2,
                      "subject": "Hi", "published": true, "created_at": TS}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!(
            "/v1/email/templates/welcome/versions/{VERSION_ID}"
        )))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "template_version", "id": VERSION_ID, "version": 2, "subject": "Hi",
            "published": true, "created_at": TS, "from": null, "reply_to": null,
            "html": "<p>Hi</p>", "text": null, "preview_text": null, "editor_json": null,
            "variables": []
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let templates = client
        .list_templates(&ListTemplatesParams {
            folder_id: Some(FOLDER_ID.into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(templates.data[0].alias.as_deref(), Some("welcome"));

    let created = client
        .create_template(&CreateTemplate {
            name: "Welcome".into(),
            html: "<p>Hi</p>".into(),
            alias: Some("welcome".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(created.variables[0].key, "name");

    client.get_template("welcome").await.unwrap();
    client
        .update_template(
            "welcome",
            &UpdateTemplate {
                subject: Some(Some("Hello".into())),
                folder_id: Some(None),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert!(client.delete_template("welcome").await.unwrap().deleted);
    client.publish_template("welcome").await.unwrap();
    client.duplicate_template("welcome").await.unwrap();

    let rendered = client
        .render_template(
            "welcome",
            &RenderTemplate {
                variables: Some(json!({"name": "Jane"})),
                version: Some("draft".into()),
            },
        )
        .await
        .unwrap();
    assert_eq!(rendered.html, "<p>Hi Jane</p>");

    client.revert_template("welcome", VERSION_ID).await.unwrap();

    let versions = client
        .list_template_versions("welcome", &ListParams::default())
        .await
        .unwrap();
    assert!(versions.data[0].published);

    let version = client
        .get_template_version("welcome", VERSION_ID)
        .await
        .unwrap();
    assert_eq!(version.version, 2);
}

#[tokio::test]
async fn template_folders_crud() {
    let server = MockServer::start().await;
    let folder = json!({
        "object": "template_folder", "id": FOLDER_ID, "name": "Onboarding",
        "created_at": TS, "updated_at": TS
    });

    Mock::given(method("GET"))
        .and(path("/v1/email/template-folders"))
        .respond_with(list(json!([folder.clone()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/template-folders"))
        .and(body_json(json!({"name": "Onboarding"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(folder.clone()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/template-folders/{FOLDER_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(folder.clone()))
        .mount(&server)
        .await;
    Mock::given(method("PATCH"))
        .and(path(format!("/v1/email/template-folders/{FOLDER_ID}")))
        .and(body_json(json!({"name": "Welcome series"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(folder))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/v1/email/template-folders/{FOLDER_ID}")))
        .respond_with(deleted("template_folder", FOLDER_ID))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    client
        .list_template_folders(&ListParams::default())
        .await
        .unwrap();
    let created = client.create_template_folder("Onboarding").await.unwrap();
    assert_eq!(created.id, FOLDER_ID);
    client.get_template_folder(FOLDER_ID).await.unwrap();
    client
        .update_template_folder(FOLDER_ID, "Welcome series")
        .await
        .unwrap();
    assert!(
        client
            .delete_template_folder(FOLDER_ID)
            .await
            .unwrap()
            .deleted
    );
}

#[tokio::test]
async fn suppressions_single_and_batch() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/suppressions"))
        .and(query_param("origin", "manual"))
        .respond_with(list(json!([suppression_json()]), false))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/suppressions"))
        .and(body_json(
            json!({"email": "bounced@example.com", "reason": "manual"}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(suppression_json()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/suppressions/bounced@example.com"))
        .respond_with(ResponseTemplate::new(200).set_body_json(suppression_json()))
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/v1/email/suppressions/{SUPPRESSION_ID}")))
        .respond_with(deleted("suppression", SUPPRESSION_ID))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/suppressions/batch/add"))
        .and(body_json(
            json!({"emails": ["a@example.com", "b@example.com"]}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "data": [{"object": "suppression", "id": SUPPRESSION_ID},
                     {"object": "suppression", "id": CONTACT_ID}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/suppressions/batch/remove"))
        .and(body_json(json!({"ids": [SUPPRESSION_ID]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"object": "suppression", "id": SUPPRESSION_ID, "deleted": true}]
        })))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1/email/suppressions/batch/remove"))
        .and(body_json(json!({"emails": ["a@example.com"]})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{"object": "suppression", "id": SUPPRESSION_ID, "deleted": true}]
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let listed = client
        .list_suppressions(&ListSuppressionsParams {
            origin: Some("manual".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(listed.data[0].reason, "manual");

    client
        .create_suppression(&CreateSuppression {
            email: "bounced@example.com".into(),
            reason: Some("manual".into()),
            ..Default::default()
        })
        .await
        .unwrap();

    let by_email = client.get_suppression("bounced@example.com").await.unwrap();
    assert_eq!(by_email.id, SUPPRESSION_ID);

    assert!(
        client
            .delete_suppression(SUPPRESSION_ID)
            .await
            .unwrap()
            .deleted
    );

    let added = client
        .add_suppressions(&["a@example.com", "b@example.com"])
        .await
        .unwrap();
    assert_eq!(added.len(), 2);

    let removed = client
        .remove_suppressions(&RemoveSuppressions::Ids(vec![SUPPRESSION_ID.into()]))
        .await
        .unwrap();
    assert!(removed[0].deleted);

    let removed = client
        .remove_suppressions(&RemoveSuppressions::Emails(vec!["a@example.com".into()]))
        .await
        .unwrap();
    assert_eq!(removed.len(), 1);
}

#[tokio::test]
async fn error_envelope_maps_onto_http_with_name_and_message() {
    let server = MockServer::start().await;

    Mock::given(method("POST"))
        .and(path("/v1/email/contacts"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({
            "statusCode": 409, "name": "conflict", "message": "a contact with this email exists"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/topics"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "statusCode": 403, "name": "invalid_api_key", "message": "API key is invalid"
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let err = client
        .create_contact(&CreateContact {
            email: "jane@example.com".into(),
            ..Default::default()
        })
        .await
        .unwrap_err();
    match err {
        PauboxError::Http { status, body } => {
            assert_eq!(status, 409);
            assert_eq!(body, "conflict: a contact with this email exists");
            assert_eq!(
                body.split_once(": "),
                Some(("conflict", "a contact with this email exists"))
            );
        }
        other => panic!("expected Http error, got {other:?}"),
    }

    let err = client
        .list_topics(&ListParams::default())
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        PauboxError::Http { status: 403, ref body } if body == "invalid_api_key: API key is invalid"
    ));
    assert_eq!(
        err.to_string(),
        "HTTP 403: invalid_api_key: API key is invalid"
    );
}

#[tokio::test]
async fn templates_auth_error_format_falls_back_to_title_and_details() {
    let server = MockServer::start().await;

    let body = json!({"errors": [{
        "code": 401,
        "details": "Access token is missing or does not match endpoint username",
        "title": "Invalid Access Token"
    }]});
    for route in [
        "/v1/email/templates",
        "/v1/email/template-folders",
        "/v1/email/suppressions",
    ] {
        Mock::given(method("GET"))
            .and(path(route))
            .respond_with(ResponseTemplate::new(401).set_body_json(body.clone()))
            .mount(&server)
            .await;
    }

    let client = make_client(&server).await;
    let expected =
        "Invalid Access Token: Access token is missing or does not match endpoint username";

    let errors = [
        client
            .list_templates(&ListTemplatesParams::default())
            .await
            .unwrap_err(),
        client
            .list_template_folders(&ListParams::default())
            .await
            .unwrap_err(),
        client
            .list_suppressions(&ListSuppressionsParams::default())
            .await
            .unwrap_err(),
    ];
    for err in errors {
        match err {
            PauboxError::Auth(message) => assert_eq!(message, expected),
            other => panic!("expected Auth error, got {other:?}"),
        }
    }
}

#[tokio::test]
async fn validation_and_not_found_envelopes_keep_their_name() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/contacts"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "statusCode": 422, "name": "validation_error",
            "message": "`after` and `before` cannot be combined"
        })))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/v1/email/segments/{SEGMENT_ID}")))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "statusCode": 404, "name": "not_found", "message": "segment not found"
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    let err = client
        .list_contacts(&ListContactsParams {
            after: Some(CONTACT_ID.into()),
            before: Some(CONTACT_ID.into()),
            ..Default::default()
        })
        .await
        .unwrap_err();
    assert!(matches!(
        err,
        PauboxError::Http { status: 422, ref body } if body.starts_with("validation_error: ")
    ));

    let err = client.get_segment(SEGMENT_ID).await.unwrap_err();
    assert!(matches!(
        err,
        PauboxError::Http { status: 404, ref body } if body == "not_found: segment not found"
    ));
}

#[tokio::test]
async fn non_envelope_errors_fall_back_to_auth_and_http() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/topics"))
        .respond_with(ResponseTemplate::new(401).set_body_string("Unauthorized"))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v1/email/exports"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>Bad gateway</html>"))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    assert!(matches!(
        client.list_topics(&ListParams::default()).await,
        Err(PauboxError::Auth(_))
    ));
    match client.list_exports(&ListParams::default()).await {
        Err(PauboxError::Http { status, body }) => {
            assert_eq!(status, 502);
            assert!(body.contains("Bad gateway"));
        }
        other => panic!("expected Http error, got {other:?}"),
    }
}

#[tokio::test]
async fn malformed_success_body_is_a_deserialize_error() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(format!("/v1/email/topics/{TOPIC_ID}")))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .mount(&server)
        .await;

    let err = make_client(&server)
        .await
        .get_topic(TOPIC_ID)
        .await
        .unwrap_err();
    assert!(matches!(err, PauboxError::Deserialize(_)));
}

#[tokio::test]
async fn path_ids_are_validated_and_encoded() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/contacts/a%2Fb@example.com"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "object": "contact", "id": CONTACT_ID, "email": "a/b@example.com",
            "unsubscribed": false, "created_at": TS, "properties": {}
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;

    for bad in ["", ".", ".."] {
        assert!(
            matches!(
                client.get_contact(bad).await,
                Err(PauboxError::Validation(_))
            ),
            "{bad:?} should be refused before a request"
        );
        assert!(matches!(
            client.delete_template(bad).await,
            Err(PauboxError::Validation(_))
        ));
    }
    assert!(server.received_requests().await.unwrap().is_empty());

    let contact = client.get_contact("a/b@example.com").await.unwrap();
    assert_eq!(contact.email, "a/b@example.com");
}

#[tokio::test]
async fn path_segments_encode_spaces_as_percent_20() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/email/templates/welcome%20email"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "statusCode": 404, "name": "not_found", "message": "template not found"
        })))
        .mount(&server)
        .await;

    let client = make_client(&server).await;
    let err = client.get_template("welcome email").await.unwrap_err();
    assert!(matches!(err, PauboxError::Http { status: 404, .. }));

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].url.path(),
        "/v1/email/templates/welcome%20email"
    );
}

#[tokio::test]
async fn dot_segments_are_refused_for_nested_paths() {
    let server = MockServer::start().await;
    let client = make_client(&server).await;

    for bad in [".", ".."] {
        assert!(matches!(
            client.remove_contact_from_segment(CONTACT_ID, bad).await,
            Err(PauboxError::Validation(_))
        ));
        assert!(matches!(
            client.unlink_segment_form(SEGMENT_ID, bad).await,
            Err(PauboxError::Validation(_))
        ));
        assert!(matches!(
            client.get_template_version(TEMPLATE_ID, bad).await,
            Err(PauboxError::Validation(_))
        ));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn broadcast_recipients_require_a_type() {
    let server = MockServer::start().await;
    let client = make_client(&server).await;

    let err = client
        .list_broadcast_recipients(BROADCAST_ID, "", &ListBroadcastRecipientsParams::default())
        .await
        .unwrap_err();
    assert!(matches!(err, PauboxError::Validation(_)));
    assert!(server.received_requests().await.unwrap().is_empty());
}
