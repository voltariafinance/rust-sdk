pub use crate::prelude::*;

/// A connection as partners and clients see it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankConnectionPortalResponse {
    /// Connection id.
    #[serde(default)]
    pub id: String,
    /// Client who connected the bank.
    #[serde(default)]
    pub client_id: String,
    /// The bank's id at the provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institution_id: Option<String>,
    /// Bank name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institution_name: Option<String>,
    /// Connection state. One of the following: active, login_required, pending_expiration, revoked, removed, unsupported
    pub status: BankConnectionStatusEnum,
    /// Why the connection is not active. One of the following: reauth_required, bank_action_required, no_accounts, consent_expiring, revoked_by_user, gone_at_provider, institution_unsupported
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_reason: Option<BankConnectionStatusReasonEnum>,
    /// Data the client agreed to share on this connection.
    #[serde(default)]
    pub features: Vec<BankConnectionFeatureEnum>,
    /// When the client's consent runs out unless they renew it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent_expires_at: Option<DateTime<FixedOffset>>,
    /// When the transactions last finished syncing in full; null while the first sync is still getting the history, and always on a connection that does not share transactions.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<DateTime<FixedOffset>>,
    /// When removal at the provider was requested; the connection shares no more data from then on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removal_requested_at: Option<DateTime<FixedOffset>>,
    /// When the connection was removed at the provider.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub removed_at: Option<DateTime<FixedOffset>>,
    /// When the client connected the bank.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
    /// Accounts shared on this connection, with their latest balances.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Vec<BankConnectionAccountResponseBase>>,
    /// True when a refresh link can be created for this connection: its status is login_required, pending_expiration or revoked, or it does not share data the partner now collects (missing_features). Never for a removed or unsupported connection, or one whose removal was asked for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub can_refresh: Option<bool>,
    /// Data the partner collects that this connection does not share yet; a refresh asks the client for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_features: Option<Vec<BankConnectionFeatureEnum>>,
}

impl BankConnectionPortalResponse {
    pub fn builder() -> BankConnectionPortalResponseBuilder {
        <BankConnectionPortalResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankConnectionPortalResponseBuilder {
    id: Option<String>,
    client_id: Option<String>,
    institution_id: Option<String>,
    institution_name: Option<String>,
    status: Option<BankConnectionStatusEnum>,
    status_reason: Option<BankConnectionStatusReasonEnum>,
    features: Option<Vec<BankConnectionFeatureEnum>>,
    consent_expires_at: Option<DateTime<FixedOffset>>,
    last_synced_at: Option<DateTime<FixedOffset>>,
    removal_requested_at: Option<DateTime<FixedOffset>>,
    removed_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
    accounts: Option<Vec<BankConnectionAccountResponseBase>>,
    can_refresh: Option<bool>,
    missing_features: Option<Vec<BankConnectionFeatureEnum>>,
}

impl BankConnectionPortalResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn institution_id(mut self, value: impl Into<String>) -> Self {
        self.institution_id = Some(value.into());
        self
    }

    pub fn institution_name(mut self, value: impl Into<String>) -> Self {
        self.institution_name = Some(value.into());
        self
    }

    pub fn status(mut self, value: BankConnectionStatusEnum) -> Self {
        self.status = Some(value);
        self
    }

    pub fn status_reason(mut self, value: BankConnectionStatusReasonEnum) -> Self {
        self.status_reason = Some(value);
        self
    }

    pub fn features(mut self, value: Vec<BankConnectionFeatureEnum>) -> Self {
        self.features = Some(value);
        self
    }

    pub fn consent_expires_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.consent_expires_at = Some(value);
        self
    }

    pub fn last_synced_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.last_synced_at = Some(value);
        self
    }

    pub fn removal_requested_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.removal_requested_at = Some(value);
        self
    }

    pub fn removed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.removed_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn accounts(mut self, value: Vec<BankConnectionAccountResponseBase>) -> Self {
        self.accounts = Some(value);
        self
    }

    pub fn can_refresh(mut self, value: bool) -> Self {
        self.can_refresh = Some(value);
        self
    }

    pub fn missing_features(mut self, value: Vec<BankConnectionFeatureEnum>) -> Self {
        self.missing_features = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankConnectionPortalResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BankConnectionPortalResponseBuilder::id)
    /// - [`client_id`](BankConnectionPortalResponseBuilder::client_id)
    /// - [`status`](BankConnectionPortalResponseBuilder::status)
    /// - [`features`](BankConnectionPortalResponseBuilder::features)
    /// - [`created_at`](BankConnectionPortalResponseBuilder::created_at)
    pub fn build(self) -> Result<BankConnectionPortalResponse, BuildError> {
        Ok(BankConnectionPortalResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            institution_id: self.institution_id,
            institution_name: self.institution_name,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            status_reason: self.status_reason,
            features: self
                .features
                .ok_or_else(|| BuildError::missing_field("features"))?,
            consent_expires_at: self.consent_expires_at,
            last_synced_at: self.last_synced_at,
            removal_requested_at: self.removal_requested_at,
            removed_at: self.removed_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            accounts: self.accounts,
            can_refresh: self.can_refresh,
            missing_features: self.missing_features,
        })
    }
}
