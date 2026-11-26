pub use crate::prelude::*;

/// A daily balance reading as partners see it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankBalanceSnapshotPortalResponse {
    /// Snapshot id.
    #[serde(default)]
    pub id: String,
    /// Account the balance belongs to.
    #[serde(default)]
    pub account_id: String,
    /// Posted balance as last reported by the bank; pending transactions are not included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<String>,
    /// Amount available to spend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_balance: Option<String>,
    /// ISO currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// When the balance was read at the bank.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub checked_at: DateTime<FixedOffset>,
}

impl BankBalanceSnapshotPortalResponse {
    pub fn builder() -> BankBalanceSnapshotPortalResponseBuilder {
        <BankBalanceSnapshotPortalResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankBalanceSnapshotPortalResponseBuilder {
    id: Option<String>,
    account_id: Option<String>,
    current_balance: Option<String>,
    available_balance: Option<String>,
    currency: Option<String>,
    checked_at: Option<DateTime<FixedOffset>>,
}

impl BankBalanceSnapshotPortalResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn current_balance(mut self, value: impl Into<String>) -> Self {
        self.current_balance = Some(value.into());
        self
    }

    pub fn available_balance(mut self, value: impl Into<String>) -> Self {
        self.available_balance = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn checked_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.checked_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankBalanceSnapshotPortalResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BankBalanceSnapshotPortalResponseBuilder::id)
    /// - [`account_id`](BankBalanceSnapshotPortalResponseBuilder::account_id)
    /// - [`checked_at`](BankBalanceSnapshotPortalResponseBuilder::checked_at)
    pub fn build(self) -> Result<BankBalanceSnapshotPortalResponse, BuildError> {
        Ok(BankBalanceSnapshotPortalResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            current_balance: self.current_balance,
            available_balance: self.available_balance,
            currency: self.currency,
            checked_at: self
                .checked_at
                .ok_or_else(|| BuildError::missing_field("checked_at"))?,
        })
    }
}
