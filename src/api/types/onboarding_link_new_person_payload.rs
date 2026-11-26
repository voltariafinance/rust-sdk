pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct OnboardingLinkNewPersonPayload {
    /// First name of the new person to save as a client contact.
    #[serde(default)]
    pub first_name: String,
    /// Last name of the new person.
    #[serde(default)]
    pub last_name: String,
    /// Email address of the new person.
    #[serde(default)]
    pub email: String,
    /// Phone number of the new person.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// Optional role or contact label for the new contact. Left neutral when omitted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

impl OnboardingLinkNewPersonPayload {
    pub fn builder() -> OnboardingLinkNewPersonPayloadBuilder {
        <OnboardingLinkNewPersonPayloadBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct OnboardingLinkNewPersonPayloadBuilder {
    first_name: Option<String>,
    last_name: Option<String>,
    email: Option<String>,
    phone: Option<String>,
    role: Option<String>,
}

impl OnboardingLinkNewPersonPayloadBuilder {
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    pub fn phone(mut self, value: impl Into<String>) -> Self {
        self.phone = Some(value.into());
        self
    }

    pub fn role(mut self, value: impl Into<String>) -> Self {
        self.role = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`OnboardingLinkNewPersonPayload`].
    /// This method will fail if any of the following fields are not set:
    /// - [`first_name`](OnboardingLinkNewPersonPayloadBuilder::first_name)
    /// - [`last_name`](OnboardingLinkNewPersonPayloadBuilder::last_name)
    /// - [`email`](OnboardingLinkNewPersonPayloadBuilder::email)
    pub fn build(self) -> Result<OnboardingLinkNewPersonPayload, BuildError> {
        Ok(OnboardingLinkNewPersonPayload {
            first_name: self
                .first_name
                .ok_or_else(|| BuildError::missing_field("first_name"))?,
            last_name: self
                .last_name
                .ok_or_else(|| BuildError::missing_field("last_name"))?,
            email: self
                .email
                .ok_or_else(|| BuildError::missing_field("email"))?,
            phone: self.phone,
            role: self.role,
        })
    }
}
