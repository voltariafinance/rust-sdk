pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct OnboardingLinkStepResponse {
    /// Step ID.
    #[serde(default)]
    pub id: String,
    /// Kind of step: `id_verification` or `open_banking`.
    pub step_type: OnboardingLinkStepTypeEnum,
    /// Specific action for the step: `verify_id`, `connect_bank`, or `reconnect_bank`.
    pub action: OnboardingLinkStepActionEnum,
    /// Current step state: `pending`, `in_progress`, `completed`, or `declined`.
    pub status: OnboardingLinkStepStatusEnum,
    /// True when an open_banking step reconnects an existing bank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_reconnect: Option<bool>,
    /// When the person first started this step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<FixedOffset>>,
    /// When this step finished.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<FixedOffset>>,
    /// When an ID verification step was declined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declined_at: Option<DateTime<FixedOffset>>,
}

impl OnboardingLinkStepResponse {
    pub fn builder() -> OnboardingLinkStepResponseBuilder {
        <OnboardingLinkStepResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnboardingLinkStepResponseBuilder {
    id: Option<String>,
    step_type: Option<OnboardingLinkStepTypeEnum>,
    action: Option<OnboardingLinkStepActionEnum>,
    status: Option<OnboardingLinkStepStatusEnum>,
    is_reconnect: Option<bool>,
    started_at: Option<DateTime<FixedOffset>>,
    completed_at: Option<DateTime<FixedOffset>>,
    declined_at: Option<DateTime<FixedOffset>>,
}

impl OnboardingLinkStepResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn step_type(mut self, value: OnboardingLinkStepTypeEnum) -> Self {
        self.step_type = Some(value);
        self
    }

    pub fn action(mut self, value: OnboardingLinkStepActionEnum) -> Self {
        self.action = Some(value);
        self
    }

    pub fn status(mut self, value: OnboardingLinkStepStatusEnum) -> Self {
        self.status = Some(value);
        self
    }

    pub fn is_reconnect(mut self, value: bool) -> Self {
        self.is_reconnect = Some(value);
        self
    }

    pub fn started_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.started_at = Some(value);
        self
    }

    pub fn completed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.completed_at = Some(value);
        self
    }

    pub fn declined_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.declined_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`OnboardingLinkStepResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](OnboardingLinkStepResponseBuilder::id)
    /// - [`step_type`](OnboardingLinkStepResponseBuilder::step_type)
    /// - [`action`](OnboardingLinkStepResponseBuilder::action)
    /// - [`status`](OnboardingLinkStepResponseBuilder::status)
    pub fn build(self) -> Result<OnboardingLinkStepResponse, BuildError> {
        Ok(OnboardingLinkStepResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            step_type: self
                .step_type
                .ok_or_else(|| BuildError::missing_field("step_type"))?,
            action: self
                .action
                .ok_or_else(|| BuildError::missing_field("action"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            is_reconnect: self.is_reconnect,
            started_at: self.started_at,
            completed_at: self.completed_at,
            declined_at: self.declined_at,
        })
    }
}
