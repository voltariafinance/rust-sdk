pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OnboardingLinkCreatePayload {
    /// Whether `person_id` refers to a `contact` or a `client_user`. Required when `person_id` is given.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_type: Option<OnboardingLinkPersonTypeEnum>,
    /// ID of an existing contact or client portal user of this client. Mutually exclusive with `new_person`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person_id: Option<String>,
    /// Details of a new person to save as a contact of the client. Mutually exclusive with `person_id`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_person: Option<OnboardingLinkNewPersonPayload>,
    /// One or more steps to include on the link: `id_verification` and/or `open_banking`.
    #[serde(default)]
    pub steps: Vec<OnboardingLinkStepTypeEnum>,
    /// How the link is shared: `email` or `copy_link`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_method: Option<OnboardingLinkShareMethodEnum>,
    /// Language code (BCP 47 locale) from the partner's configured client portal languages. Defaults to the partner's default language when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Optional personal note shown at the top of the email.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personal_note: Option<String>,
}

impl OnboardingLinkCreatePayload {
    pub fn builder() -> OnboardingLinkCreatePayloadBuilder {
        <OnboardingLinkCreatePayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnboardingLinkCreatePayloadBuilder {
    person_type: Option<OnboardingLinkPersonTypeEnum>,
    person_id: Option<String>,
    new_person: Option<OnboardingLinkNewPersonPayload>,
    steps: Option<Vec<OnboardingLinkStepTypeEnum>>,
    share_method: Option<OnboardingLinkShareMethodEnum>,
    language: Option<String>,
    personal_note: Option<String>,
}

impl OnboardingLinkCreatePayloadBuilder {
    pub fn person_type(mut self, value: OnboardingLinkPersonTypeEnum) -> Self {
        self.person_type = Some(value);
        self
    }

    pub fn person_id(mut self, value: impl Into<String>) -> Self {
        self.person_id = Some(value.into());
        self
    }

    pub fn new_person(mut self, value: OnboardingLinkNewPersonPayload) -> Self {
        self.new_person = Some(value);
        self
    }

    pub fn steps(mut self, value: Vec<OnboardingLinkStepTypeEnum>) -> Self {
        self.steps = Some(value);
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

    pub fn personal_note(mut self, value: impl Into<String>) -> Self {
        self.personal_note = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OnboardingLinkCreatePayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`steps`](OnboardingLinkCreatePayloadBuilder::steps)
    pub fn build(self) -> Result<OnboardingLinkCreatePayload, BuildError> {
        Ok(OnboardingLinkCreatePayload {
            person_type: self.person_type,
            person_id: self.person_id,
            new_person: self.new_person,
            steps: self
                .steps
                .ok_or_else(|| BuildError::missing_field("steps"))?,
            share_method: self.share_method,
            language: self.language,
            personal_note: self.personal_note,
        })
    }
}
