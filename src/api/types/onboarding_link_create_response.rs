pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OnboardingLinkCreateResponse {
    /// Onboarding link ID.
    #[serde(default)]
    pub id: String,
    /// ID of the client this link belongs to.
    #[serde(default)]
    pub client_id: String,
    /// Whether the person is a `contact` or `client_user`.
    pub person_type: OnboardingLinkPersonTypeEnum,
    /// ID of the contact or client portal user.
    #[serde(default)]
    pub person_id: String,
    /// Full name of the person.
    #[serde(default)]
    pub person_name: String,
    /// First name of the person.
    #[serde(default)]
    pub person_first_name: String,
    /// Last name of the person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_last_name: Option<String>,
    /// Email address of the person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_email: Option<String>,
    /// Phone number of the person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_phone: Option<String>,
    /// Current link state: `sent`, `in_progress`, `completed`, `cancelled`, or `expired`.
    pub status: OnboardingLinkStatusEnum,
    /// How the link was shared: `email` or `copy_link`.
    pub share_method: OnboardingLinkShareMethodEnum,
    /// Language (BCP 47 locale) selected for the email and link page.
    #[serde(default)]
    pub language: String,
    /// Where the link was created: `console`, `partner_portal`, or `partner_api`.
    pub created_via: OnboardingLinkSourceEnum,
    /// Display name of the user who created the link, when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_name: Option<String>,
    /// When the link was created.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// When the link expires (30 days from creation).
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
    /// When the person first opened the link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_opened_at: Option<DateTime<FixedOffset>>,
    /// When all steps on the link completed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<FixedOffset>>,
    /// When the link was marked expired.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expired_at: Option<DateTime<FixedOffset>>,
    /// When the link was cancelled or replaced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancelled_at: Option<DateTime<FixedOffset>>,
    /// Why a cancelled link was cancelled (`manual` or `replaced`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_reason: Option<OnboardingLinkCancelReasonEnum>,
    /// Number of reminder emails sent for this link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reminders_sent_count: Option<i64>,
    /// When the most recent reminder email was sent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_reminded_at: Option<DateTime<FixedOffset>>,
    /// Steps included on this link with their current states.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<OnboardingLinkStepResponse>>,
    /// Most recent activity entry on this link.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_activity: Option<OnboardingLinkActivityResponse>,
    /// Full no-login link address on the partner's client portal.
    #[serde(default)]
    pub url: String,
    /// Optional personal note included when the link was emailed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personal_note: Option<String>,
    /// Earlier open link for this person replaced by this link, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaces_link_id: Option<String>,
    /// Activity history for this link, newest first.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub activities: Option<Vec<OnboardingLinkActivityResponse>>,
    /// ID of an earlier open link for the same person that was cancelled when this link was created, or null when none existed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancelled_link_id: Option<String>,
}

impl OnboardingLinkCreateResponse {
    pub fn builder() -> OnboardingLinkCreateResponseBuilder {
        <OnboardingLinkCreateResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnboardingLinkCreateResponseBuilder {
    id: Option<String>,
    client_id: Option<String>,
    person_type: Option<OnboardingLinkPersonTypeEnum>,
    person_id: Option<String>,
    person_name: Option<String>,
    person_first_name: Option<String>,
    person_last_name: Option<String>,
    person_email: Option<String>,
    person_phone: Option<String>,
    status: Option<OnboardingLinkStatusEnum>,
    share_method: Option<OnboardingLinkShareMethodEnum>,
    language: Option<String>,
    created_via: Option<OnboardingLinkSourceEnum>,
    created_by_name: Option<String>,
    created_at: Option<DateTime<FixedOffset>>,
    expires_at: Option<DateTime<FixedOffset>>,
    first_opened_at: Option<DateTime<FixedOffset>>,
    completed_at: Option<DateTime<FixedOffset>>,
    expired_at: Option<DateTime<FixedOffset>>,
    cancelled_at: Option<DateTime<FixedOffset>>,
    cancel_reason: Option<OnboardingLinkCancelReasonEnum>,
    reminders_sent_count: Option<i64>,
    last_reminded_at: Option<DateTime<FixedOffset>>,
    steps: Option<Vec<OnboardingLinkStepResponse>>,
    latest_activity: Option<OnboardingLinkActivityResponse>,
    url: Option<String>,
    personal_note: Option<String>,
    replaces_link_id: Option<String>,
    activities: Option<Vec<OnboardingLinkActivityResponse>>,
    cancelled_link_id: Option<String>,
}

impl OnboardingLinkCreateResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn person_type(mut self, value: OnboardingLinkPersonTypeEnum) -> Self {
        self.person_type = Some(value);
        self
    }

    pub fn person_id(mut self, value: impl Into<String>) -> Self {
        self.person_id = Some(value.into());
        self
    }

    pub fn person_name(mut self, value: impl Into<String>) -> Self {
        self.person_name = Some(value.into());
        self
    }

    pub fn person_first_name(mut self, value: impl Into<String>) -> Self {
        self.person_first_name = Some(value.into());
        self
    }

    pub fn person_last_name(mut self, value: impl Into<String>) -> Self {
        self.person_last_name = Some(value.into());
        self
    }

    pub fn person_email(mut self, value: impl Into<String>) -> Self {
        self.person_email = Some(value.into());
        self
    }

    pub fn person_phone(mut self, value: impl Into<String>) -> Self {
        self.person_phone = Some(value.into());
        self
    }

    pub fn status(mut self, value: OnboardingLinkStatusEnum) -> Self {
        self.status = Some(value);
        self
    }

    pub fn share_method(mut self, value: OnboardingLinkShareMethodEnum) -> Self {
        self.share_method = Some(value);
        self
    }

    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    pub fn created_via(mut self, value: OnboardingLinkSourceEnum) -> Self {
        self.created_via = Some(value);
        self
    }

    pub fn created_by_name(mut self, value: impl Into<String>) -> Self {
        self.created_by_name = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn first_opened_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.first_opened_at = Some(value);
        self
    }

    pub fn completed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.completed_at = Some(value);
        self
    }

    pub fn expired_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expired_at = Some(value);
        self
    }

    pub fn cancelled_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.cancelled_at = Some(value);
        self
    }

    pub fn cancel_reason(mut self, value: OnboardingLinkCancelReasonEnum) -> Self {
        self.cancel_reason = Some(value);
        self
    }

    pub fn reminders_sent_count(mut self, value: i64) -> Self {
        self.reminders_sent_count = Some(value);
        self
    }

    pub fn last_reminded_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_reminded_at = Some(value);
        self
    }

    pub fn steps(mut self, value: Vec<OnboardingLinkStepResponse>) -> Self {
        self.steps = Some(value);
        self
    }

    pub fn latest_activity(mut self, value: OnboardingLinkActivityResponse) -> Self {
        self.latest_activity = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn personal_note(mut self, value: impl Into<String>) -> Self {
        self.personal_note = Some(value.into());
        self
    }

    pub fn replaces_link_id(mut self, value: impl Into<String>) -> Self {
        self.replaces_link_id = Some(value.into());
        self
    }

    pub fn activities(mut self, value: Vec<OnboardingLinkActivityResponse>) -> Self {
        self.activities = Some(value);
        self
    }

    pub fn cancelled_link_id(mut self, value: impl Into<String>) -> Self {
        self.cancelled_link_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OnboardingLinkCreateResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](OnboardingLinkCreateResponseBuilder::id)
    /// - [`client_id`](OnboardingLinkCreateResponseBuilder::client_id)
    /// - [`person_type`](OnboardingLinkCreateResponseBuilder::person_type)
    /// - [`person_id`](OnboardingLinkCreateResponseBuilder::person_id)
    /// - [`person_name`](OnboardingLinkCreateResponseBuilder::person_name)
    /// - [`person_first_name`](OnboardingLinkCreateResponseBuilder::person_first_name)
    /// - [`status`](OnboardingLinkCreateResponseBuilder::status)
    /// - [`share_method`](OnboardingLinkCreateResponseBuilder::share_method)
    /// - [`language`](OnboardingLinkCreateResponseBuilder::language)
    /// - [`created_via`](OnboardingLinkCreateResponseBuilder::created_via)
    /// - [`created_at`](OnboardingLinkCreateResponseBuilder::created_at)
    /// - [`expires_at`](OnboardingLinkCreateResponseBuilder::expires_at)
    /// - [`url`](OnboardingLinkCreateResponseBuilder::url)
    pub fn build(self) -> Result<OnboardingLinkCreateResponse, BuildError> {
        Ok(OnboardingLinkCreateResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            person_type: self
                .person_type
                .ok_or_else(|| BuildError::missing_field("person_type"))?,
            person_id: self
                .person_id
                .ok_or_else(|| BuildError::missing_field("person_id"))?,
            person_name: self
                .person_name
                .ok_or_else(|| BuildError::missing_field("person_name"))?,
            person_first_name: self
                .person_first_name
                .ok_or_else(|| BuildError::missing_field("person_first_name"))?,
            person_last_name: self.person_last_name,
            person_email: self.person_email,
            person_phone: self.person_phone,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            share_method: self
                .share_method
                .ok_or_else(|| BuildError::missing_field("share_method"))?,
            language: self
                .language
                .ok_or_else(|| BuildError::missing_field("language"))?,
            created_via: self
                .created_via
                .ok_or_else(|| BuildError::missing_field("created_via"))?,
            created_by_name: self.created_by_name,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            first_opened_at: self.first_opened_at,
            completed_at: self.completed_at,
            expired_at: self.expired_at,
            cancelled_at: self.cancelled_at,
            cancel_reason: self.cancel_reason,
            reminders_sent_count: self.reminders_sent_count,
            last_reminded_at: self.last_reminded_at,
            steps: self.steps,
            latest_activity: self.latest_activity,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            personal_note: self.personal_note,
            replaces_link_id: self.replaces_link_id,
            activities: self.activities,
            cancelled_link_id: self.cancelled_link_id,
        })
    }
}
