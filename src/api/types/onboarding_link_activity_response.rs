pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OnboardingLinkActivityResponse {
    /// Activity event ID.
    #[serde(default)]
    pub id: String,
    /// Step ID when this event pertains to a specific step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step_id: Option<String>,
    /// Activity event type.
    pub event_type: OnboardingLinkEventTypeEnum,
    /// Who triggered this event: `ops`, `partner_user`, `partner_api`, `recipient`, or `system`.
    pub actor_type: OnboardingLinkActorTypeEnum,
    /// Display name of the person who performed the action, when applicable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actor_name: Option<String>,
    /// Event-specific metadata such as device type or step type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<HashMap<String, serde_json::Value>>,
    /// When this activity occurred.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
}

impl OnboardingLinkActivityResponse {
    pub fn builder() -> OnboardingLinkActivityResponseBuilder {
        <OnboardingLinkActivityResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnboardingLinkActivityResponseBuilder {
    id: Option<String>,
    step_id: Option<String>,
    event_type: Option<OnboardingLinkEventTypeEnum>,
    actor_type: Option<OnboardingLinkActorTypeEnum>,
    actor_name: Option<String>,
    details: Option<HashMap<String, serde_json::Value>>,
    created_at: Option<DateTime<FixedOffset>>,
}

impl OnboardingLinkActivityResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn step_id(mut self, value: impl Into<String>) -> Self {
        self.step_id = Some(value.into());
        self
    }

    pub fn event_type(mut self, value: OnboardingLinkEventTypeEnum) -> Self {
        self.event_type = Some(value);
        self
    }

    pub fn actor_type(mut self, value: OnboardingLinkActorTypeEnum) -> Self {
        self.actor_type = Some(value);
        self
    }

    pub fn actor_name(mut self, value: impl Into<String>) -> Self {
        self.actor_name = Some(value.into());
        self
    }

    pub fn details(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.details = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnboardingLinkActivityResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](OnboardingLinkActivityResponseBuilder::id)
    /// - [`event_type`](OnboardingLinkActivityResponseBuilder::event_type)
    /// - [`actor_type`](OnboardingLinkActivityResponseBuilder::actor_type)
    /// - [`created_at`](OnboardingLinkActivityResponseBuilder::created_at)
    pub fn build(self) -> Result<OnboardingLinkActivityResponse, BuildError> {
        Ok(OnboardingLinkActivityResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            step_id: self.step_id,
            event_type: self
                .event_type
                .ok_or_else(|| BuildError::missing_field("event_type"))?,
            actor_type: self
                .actor_type
                .ok_or_else(|| BuildError::missing_field("actor_type"))?,
            actor_name: self.actor_name,
            details: self.details,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
