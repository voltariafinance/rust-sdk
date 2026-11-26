pub use crate::prelude::*;

/// Query parameters for partner_list_client_onboarding_links
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PartnerListClientOnboardingLinksQueryRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<OnboardingLinkStateFilterEnum>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

impl PartnerListClientOnboardingLinksQueryRequest {
    pub fn builder() -> PartnerListClientOnboardingLinksQueryRequestBuilder {
        <PartnerListClientOnboardingLinksQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerListClientOnboardingLinksQueryRequestBuilder {
    state: Option<OnboardingLinkStateFilterEnum>,
    page: Option<i64>,
    page_size: Option<i64>,
}

impl PartnerListClientOnboardingLinksQueryRequestBuilder {
    pub fn state(mut self, value: OnboardingLinkStateFilterEnum) -> Self {
        self.state = Some(value);
        self
    }

    pub fn page(mut self, value: i64) -> Self {
        self.page = Some(value);
        self
    }

    pub fn page_size(mut self, value: i64) -> Self {
        self.page_size = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerListClientOnboardingLinksQueryRequest`].
    pub fn build(self) -> Result<PartnerListClientOnboardingLinksQueryRequest, BuildError> {
        Ok(PartnerListClientOnboardingLinksQueryRequest {
            state: self.state,
            page: self.page,
            page_size: self.page_size,
        })
    }
}
