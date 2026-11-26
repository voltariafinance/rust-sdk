use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct OnboardingLinksClient {
    pub http_client: HttpClient,
}

impl OnboardingLinksClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Retrieve onboarding links created for one of your clients, newest first, together with counts per state.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn partner_list_client_onboarding_links(
        &self,
        client_id: &str,
        request: &PartnerListClientOnboardingLinksQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<OnboardingLinkListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/onboarding-links", client_id),
                None,
                QueryBuilder::new()
                    .serialize("state", request.state.clone())
                    .int("page", request.page.clone())
                    .int("page_size", request.page_size.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a 30-day no-login onboarding link for one of your client's people, with or without sending the email. Cancels any existing open link for the same person.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn partner_create_client_onboarding_link(
        &self,
        client_id: &str,
        request: &OnboardingLinkCreatePayload,
        options: Option<RequestOptions>,
    ) -> Result<OnboardingLinkCreateResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/clients/{}/onboarding-links", client_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Retrieve a single onboarding link with its full address, step states, and activity history newest first.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn partner_get_client_onboarding_link(
        &self,
        client_id: &str,
        link_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<OnboardingLinkDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/onboarding-links/{}", client_id, link_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Cancel an open onboarding link so it can no longer be used.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn partner_cancel_client_onboarding_link(
        &self,
        client_id: &str,
        link_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<OnboardingLinkDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v2/clients/{}/onboarding-links/{}/cancel",
                    client_id, link_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Email the reminder template listing remaining open steps for an open link whose person has an email address.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn partner_remind_client_onboarding_link(
        &self,
        client_id: &str,
        link_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<OnboardingLinkDetailResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v2/clients/{}/onboarding-links/{}/remind",
                    client_id, link_id
                ),
                None,
                None,
                options,
            )
            .await
    }
}
