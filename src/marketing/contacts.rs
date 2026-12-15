use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{
    send, url, url_with_query, Deleted, List, ListParams, ObjectRef, SegmentInput,
    TopicSubscriptionInput,
};
use crate::client::PauboxClient;
use crate::error::PauboxError;

/// A contact as returned in lists.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactSummary {
    /// Object type, always `contact`.
    #[serde(default)]
    pub object: String,
    /// Contact id (UUID).
    pub id: String,
    /// Email address.
    pub email: String,
    /// First name, if set.
    #[serde(default)]
    pub first_name: Option<String>,
    /// Last name, if set.
    #[serde(default)]
    pub last_name: Option<String>,
    /// Whether the contact is globally unsubscribed from marketing email.
    #[serde(default)]
    pub unsubscribed: bool,
    /// When the contact was created (RFC 3339).
    pub created_at: String,
    /// When the contact was soft-deleted; set only while it can still be restored.
    #[serde(default)]
    pub deleted_at: Option<String>,
    /// Last moment a soft-deleted contact can be restored (`deleted_at` + 30 days); `None` for a live contact.
    #[serde(default)]
    pub restorable_until: Option<String>,
}

/// A single contact, with its property values.
#[derive(Debug, Clone, Deserialize)]
pub struct Contact {
    /// Object type, always `contact`.
    #[serde(default)]
    pub object: String,
    /// Contact id (UUID).
    pub id: String,
    /// Email address.
    pub email: String,
    /// First name, if set.
    #[serde(default)]
    pub first_name: Option<String>,
    /// Last name, if set.
    #[serde(default)]
    pub last_name: Option<String>,
    /// Whether the contact is globally unsubscribed from marketing email.
    #[serde(default)]
    pub unsubscribed: bool,
    /// Property key to typed value. Only keys with a stored value whose property still exists; fallback values are not applied.
    #[serde(default)]
    pub properties: BTreeMap<String, TypedPropertyValue>,
    /// When the contact was created (RFC 3339).
    pub created_at: String,
    /// When the contact was last updated (RFC 3339).
    #[serde(default)]
    pub updated_at: Option<String>,
    /// When the contact was soft-deleted; set only while it can still be restored.
    #[serde(default)]
    pub deleted_at: Option<String>,
    /// Last moment a soft-deleted contact can be restored (`deleted_at` + 30 days); `None` for a live contact.
    #[serde(default)]
    pub restorable_until: Option<String>,
}

/// A contact property value together with its property type.
#[derive(Debug, Clone, Deserialize)]
pub struct TypedPropertyValue {
    /// The stored value.
    pub value: Value,
    /// Property type: `string`, `number`, `boolean` or `date`.
    #[serde(rename = "type")]
    pub value_type: String,
}

/// Result of [`PauboxClient::create_contact`].
#[derive(Debug, Clone, Deserialize)]
pub struct CreatedContact {
    /// Object type, always `contact`.
    #[serde(default)]
    pub object: String,
    /// Contact id (UUID).
    pub id: String,
    /// `true` when a contact deleted less than 30 days ago came back with its old `id`; `false` for a new contact.
    #[serde(default)]
    pub restored: bool,
}

/// Result of [`PauboxClient::delete_contact`]: the [`Deleted`](super::Deleted) envelope plus the restore deadline.
#[derive(Debug, Clone, Deserialize)]
pub struct DeletedContact {
    /// Object type, always `contact`.
    #[serde(default)]
    pub object: String,
    /// Id of the deleted contact.
    pub id: String,
    /// Always `true`.
    #[serde(default)]
    pub deleted: bool,
    /// Last moment the contact can be restored (`deleted_at` + 30 days).
    #[serde(default)]
    pub restorable_until: Option<String>,
}

/// Filters and paging for [`PauboxClient::list_contacts`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListContactsParams {
    /// Only contacts in this segment.
    pub segment_id: Option<String>,
    /// Substring of the email address; at least 3 characters.
    pub search: Option<String>,
    /// List soft-deleted contacts that can still be restored.
    pub deleted: Option<bool>,
    /// Only contacts in any of these states (`subscribed`, `unsubscribed`, `deleted`); overrides `deleted`.
    pub status: Vec<String>,
    /// Page size, 1–100.
    pub limit: Option<u32>,
    /// Cursor: the last id of the previous page, to fetch the next (older) page.
    pub after: Option<String>,
    /// Cursor: the first id of the current page, to fetch the previous (newer) page.
    pub before: Option<String>,
}

/// Request body for [`PauboxClient::create_contact`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateContact {
    /// Email address (required). Compared case-insensitively.
    pub email: String,
    /// First name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// Last name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// Create the contact globally unsubscribed from marketing email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<bool>,
    /// Property key to value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, Value>>,
    /// Static segments to add the contact to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<SegmentInput>>,
    /// Topic subscriptions to set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<TopicSubscriptionInput>>,
}

/// Request body for [`PauboxClient::update_contact`]. Only the fields that are set are sent.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateContact {
    /// New first name; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<Option<String>>,
    /// New last name; `Some(None)` clears it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<Option<String>>,
    /// `true` unsubscribes the contact from all marketing email, `false` resubscribes. Recorded in consent history.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unsubscribed: Option<bool>,
    /// Properties to merge: a key set to a value is stored, `Value::Null` clears it, and keys left out keep their value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, Value>>,
}

/// A segment the contact belongs to.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactSegment {
    /// Segment id (UUID).
    pub id: String,
    /// Segment name.
    pub name: String,
    /// Segment type: `static` or `dynamic`.
    #[serde(rename = "type")]
    pub segment_type: String,
    /// When the segment was created (RFC 3339).
    pub created_at: String,
}

/// A topic and the contact's subscription to it.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactTopic {
    /// Topic id (UUID).
    pub id: String,
    /// Topic name.
    pub name: String,
    /// Topic description, if set.
    #[serde(default)]
    pub description: Option<String>,
    /// The contact's subscription: `opt_in` or `opt_out`.
    pub subscription: String,
}

/// Request body for [`PauboxClient::update_contact_topics`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateContactTopics {
    /// Topic subscriptions to set; topics not listed keep their state.
    pub topics: Vec<TopicSubscriptionInput>,
}

/// One entry in a contact's activity timeline.
#[derive(Debug, Clone, Deserialize)]
pub struct ActivityItem {
    /// Entry id.
    pub id: String,
    /// Entry type, for example `contact.created`, `contact.unsubscribed` or `email.opened`.
    #[serde(rename = "type")]
    pub activity_type: String,
    /// When it happened (RFC 3339).
    pub occurred_at: String,
    /// Type-specific fields, such as `broadcast_id`, `segment_id` or `url`. Never message content.
    #[serde(default)]
    pub data: Value,
}

/// Filters and paging for [`PauboxClient::list_contact_activity`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListContactActivityParams {
    /// Only entries of this [`ActivityItem::activity_type`]; an unknown type gives an empty list.
    #[serde(rename = "type")]
    pub activity_type: Option<String>,
    /// Page size, 1–100.
    pub limit: Option<u32>,
    /// Cursor: the last id of the previous page, to fetch the next (older) page.
    pub after: Option<String>,
    /// Cursor: the first id of the current page, to fetch the previous (newer) page.
    pub before: Option<String>,
}

/// Engagement across the broadcast and automation emails sent to a contact in the last 90 days.
#[derive(Debug, Clone, Deserialize)]
pub struct ContactEngagement {
    /// Object type, always `contact_engagement`.
    #[serde(default)]
    pub object: String,
    /// Contact id (UUID).
    pub contact_id: String,
    /// Days covered, counted back from now. Always `90`.
    #[serde(default)]
    pub window_days: i64,
    /// Emails delivered, including those later marked as spam.
    #[serde(default)]
    pub delivered: i64,
    /// Emails opened at least once.
    #[serde(default)]
    pub opened: i64,
    /// Emails clicked at least once by a person; link-scanner clicks are left out.
    #[serde(default)]
    pub clicked: i64,
    /// `opened` / `delivered`; `0` when nothing was delivered.
    #[serde(default)]
    pub open_rate: f64,
    /// `clicked` / `delivered`; `0` when nothing was delivered.
    #[serde(default)]
    pub click_rate: f64,
    /// Latest first-open time among the counted emails; `None` if none was opened.
    #[serde(default)]
    pub last_opened_at: Option<String>,
    /// Latest first-click time among the counted emails; `None` if none was clicked.
    #[serde(default)]
    pub last_clicked_at: Option<String>,
}

/// One consent change. Kept even after the contact is deleted.
#[derive(Debug, Clone, Deserialize)]
pub struct ConsentRecord {
    /// Record id.
    pub id: String,
    /// When the change happened (RFC 3339).
    pub occurred_at: String,
    /// `global` or `topic`.
    pub scope: String,
    /// The topic, for a `topic` change.
    #[serde(default)]
    pub topic_id: Option<String>,
    /// `unsubscribed`, `resubscribed`, `subscribed`, `opted_in` or `opted_out`.
    pub action: String,
    /// Where the change came from.
    pub source: ConsentSource,
}

/// The origin of a [`ConsentRecord`].
#[derive(Debug, Clone, Deserialize)]
pub struct ConsentSource {
    /// Source type, for example `unsubscribe_link`, `preferences_page`, `api_key`, `dashboard_user`, `import`, `automation` or `form`.
    #[serde(rename = "type")]
    pub source_type: String,
    /// The API key, dashboard user, import, automation or form behind the change, when there is one.
    #[serde(default)]
    pub id: Option<String>,
    /// The broadcast whose unsubscribe or preferences link was used, when known.
    #[serde(default)]
    pub broadcast_id: Option<String>,
}

impl PauboxClient {
    /// List contacts, newest first (`GET /contacts`).
    ///
    /// Soft-deleted contacts appear only with `deleted` set or a `status` that includes `deleted`.
    pub async fn list_contacts(
        &self,
        params: &ListContactsParams,
    ) -> Result<List<ContactSummary>, PauboxError> {
        let url = url_with_query(self, &["contacts"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Create a contact (`POST /contacts`).
    ///
    /// A live contact with the same email is a 409 `conflict`. The email of a contact deleted less than 30 days ago restores that contact with its old id ([`CreatedContact::restored`] is `true`) and applies the body as an update.
    pub async fn create_contact(
        &self,
        contact: &CreateContact,
    ) -> Result<CreatedContact, PauboxError> {
        let url = url(self, &["contacts"])?;
        send(self, self.http.post(url).json(contact)).await
    }

    /// Get a contact by id or email address (`GET /contacts/{contact}`).
    ///
    /// A soft-deleted contact is 404 `not_found`.
    pub async fn get_contact(&self, contact: &str) -> Result<Contact, PauboxError> {
        let url = url(self, &["contacts", contact])?;
        send(self, self.http.get(url)).await
    }

    /// Update a contact by id or email address (`PATCH /contacts/{contact}`). Only the fields set on `changes` are sent.
    pub async fn update_contact(
        &self,
        contact: &str,
        changes: &UpdateContact,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact])?;
        send(self, self.http.patch(url).json(changes)).await
    }

    /// Soft-delete a contact by id or email address (`DELETE /contacts/{contact}`).
    ///
    /// The contact can be restored with [`PauboxClient::restore_contact`] until [`DeletedContact::restorable_until`], 30 days later; after that it is erased.
    pub async fn delete_contact(&self, contact: &str) -> Result<DeletedContact, PauboxError> {
        let url = url(self, &["contacts", contact])?;
        send(self, self.http.delete(url)).await
    }

    /// Restore a soft-deleted contact by id or email address (`POST /contacts/{contact}/restore`).
    ///
    /// The contact keeps its id, segment memberships and topic subscriptions. 409 `conflict` when it isn't deleted; 404 `not_found` once the restore window has passed.
    pub async fn restore_contact(&self, contact: &str) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact, "restore"])?;
        send(self, self.http.post(url)).await
    }

    /// List the segments a contact belongs to (`GET /contacts/{contact}/segments`).
    pub async fn list_contact_segments(
        &self,
        contact: &str,
        params: &ListParams,
    ) -> Result<List<ContactSegment>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "segments"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Add a contact to a static segment (`POST /contacts/{contact}/segments/{segment_id}`).
    ///
    /// Returns the segment's id. Adding an existing member changes nothing; a dynamic segment is 409 `conflict`.
    pub async fn add_contact_to_segment(
        &self,
        contact: &str,
        segment_id: &str,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact, "segments", segment_id])?;
        send(self, self.http.post(url)).await
    }

    /// Remove a contact from a static segment (`DELETE /contacts/{contact}/segments/{segment_id}`).
    ///
    /// Returns the contact's id. 404 `not_found` when the contact isn't a member; a dynamic segment is 409 `conflict`.
    pub async fn remove_contact_from_segment(
        &self,
        contact: &str,
        segment_id: &str,
    ) -> Result<Deleted, PauboxError> {
        let url = url(self, &["contacts", contact, "segments", segment_id])?;
        send(self, self.http.delete(url)).await
    }

    /// List a contact's topic subscriptions (`GET /contacts/{contact}/topics`).
    pub async fn list_contact_topics(
        &self,
        contact: &str,
        params: &ListParams,
    ) -> Result<List<ContactTopic>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "topics"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Set a contact's subscriptions to the listed topics (`PATCH /contacts/{contact}/topics`). Other topics keep their state.
    pub async fn update_contact_topics(
        &self,
        contact: &str,
        topics: &UpdateContactTopics,
    ) -> Result<ObjectRef, PauboxError> {
        let url = url(self, &["contacts", contact, "topics"])?;
        send(self, self.http.patch(url).json(topics)).await
    }

    /// List a contact's activity timeline, newest first (`GET /contacts/{contact}/activity`).
    pub async fn list_contact_activity(
        &self,
        contact: &str,
        params: &ListContactActivityParams,
    ) -> Result<List<ActivityItem>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "activity"], params)?;
        send(self, self.http.get(url)).await
    }

    /// Get a contact's engagement over the last 90 days (`GET /contacts/{contact}/engagement`).
    pub async fn get_contact_engagement(
        &self,
        contact: &str,
    ) -> Result<ContactEngagement, PauboxError> {
        let url = url(self, &["contacts", contact, "engagement"])?;
        send(self, self.http.get(url)).await
    }

    /// List a contact's consent changes, newest first (`GET /contacts/{contact}/consent-history`).
    pub async fn list_contact_consent_history(
        &self,
        contact: &str,
        params: &ListParams,
    ) -> Result<List<ConsentRecord>, PauboxError> {
        let url = url_with_query(self, &["contacts", contact, "consent-history"], params)?;
        send(self, self.http.get(url)).await
    }
}
