pub use crate::prelude::*;

/// A link that starts a new bank connection or refreshes an existing one.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankConnectionLinkResponse {
    /// Link id.
    #[serde(default)]
    pub id: String,
    /// Client the link is for.
    #[serde(default)]
    pub client_id: String,
    /// new starts a new connection, update refreshes connection_id. One of the following: new, update
    pub link_type: BankConnectionLinkTypeEnum,
    /// pending until the client finishes or leaves the flow, or the link expires. While the link is valid, exited and expired can still turn completed when the client comes back and connects. One of the following: pending, completed, exited, expired
    pub status: BankConnectionLinkStatusEnum,
    /// Page that runs the bank connection flow; open it in a new tab or window, never in an iframe. Only while the link is pending.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// For an update link, the connection it refreshes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_id: Option<String>,
    /// Set when the client connected the same bank accounts they had already connected: nothing new was kept, and this existing connection stays in use. Refresh it when its can_refresh is true.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duplicate_connection_id: Option<String>,
    /// Data the client is asked to share.
    #[serde(default)]
    pub features: Vec<BankConnectionFeatureEnum>,
    /// When the link stops working.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub expires_at: DateTime<FixedOffset>,
    /// When the client first finished the flow; a later session on the same link does not move it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub completed_at: Option<DateTime<FixedOffset>>,
    /// When the link was created.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
}

impl BankConnectionLinkResponse {
    pub fn builder() -> BankConnectionLinkResponseBuilder {
        <BankConnectionLinkResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankConnectionLinkResponseBuilder {
    id: Option<String>,
    client_id: Option<String>,
    link_type: Option<BankConnectionLinkTypeEnum>,
    status: Option<BankConnectionLinkStatusEnum>,
    url: Option<String>,
    connection_id: Option<String>,
    duplicate_connection_id: Option<String>,
    features: Option<Vec<BankConnectionFeatureEnum>>,
    expires_at: Option<DateTime<FixedOffset>>,
    completed_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
}

impl BankConnectionLinkResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn link_type(mut self, value: BankConnectionLinkTypeEnum) -> Self {
        self.link_type = Some(value);
        self
    }

    pub fn status(mut self, value: BankConnectionLinkStatusEnum) -> Self {
        self.status = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn duplicate_connection_id(mut self, value: impl Into<String>) -> Self {
        self.duplicate_connection_id = Some(value.into());
        self
    }

    pub fn features(mut self, value: Vec<BankConnectionFeatureEnum>) -> Self {
        self.features = Some(value);
        self
    }

    pub fn expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.expires_at = Some(value);
        self
    }

    pub fn completed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.completed_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankConnectionLinkResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BankConnectionLinkResponseBuilder::id)
    /// - [`client_id`](BankConnectionLinkResponseBuilder::client_id)
    /// - [`link_type`](BankConnectionLinkResponseBuilder::link_type)
    /// - [`status`](BankConnectionLinkResponseBuilder::status)
    /// - [`features`](BankConnectionLinkResponseBuilder::features)
    /// - [`expires_at`](BankConnectionLinkResponseBuilder::expires_at)
    /// - [`created_at`](BankConnectionLinkResponseBuilder::created_at)
    pub fn build(self) -> Result<BankConnectionLinkResponse, BuildError> {
        Ok(BankConnectionLinkResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            link_type: self
                .link_type
                .ok_or_else(|| BuildError::missing_field("link_type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            url: self.url,
            connection_id: self.connection_id,
            duplicate_connection_id: self.duplicate_connection_id,
            features: self
                .features
                .ok_or_else(|| BuildError::missing_field("features"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            completed_at: self.completed_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
