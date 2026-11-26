pub use crate::prelude::*;

/// A transaction as partners see it.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankTransactionPortalResponse {
    /// Transaction id.
    #[serde(default)]
    pub id: String,
    /// Connection the transaction came through.
    #[serde(default)]
    pub connection_id: String,
    /// Account the transaction is on.
    #[serde(default)]
    pub account_id: String,
    /// Signed amount: positive is money in, negative is money out.
    #[serde(default)]
    pub amount: String,
    /// ISO currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Date the transaction posted, or the pending date.
    #[serde(default)]
    pub date: NaiveDate,
    /// Date the transaction was authorised.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub authorized_date: Option<NaiveDate>,
    /// Description as the bank gives it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Merchant name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merchant_name: Option<String>,
    /// Top-level category.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// True while the transaction has not posted.
    #[serde(default)]
    pub pending: bool,
}

impl BankTransactionPortalResponse {
    pub fn builder() -> BankTransactionPortalResponseBuilder {
        <BankTransactionPortalResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankTransactionPortalResponseBuilder {
    id: Option<String>,
    connection_id: Option<String>,
    account_id: Option<String>,
    amount: Option<String>,
    currency: Option<String>,
    date: Option<NaiveDate>,
    authorized_date: Option<NaiveDate>,
    description: Option<String>,
    merchant_name: Option<String>,
    category: Option<String>,
    pending: Option<bool>,
}

impl BankTransactionPortalResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    pub fn authorized_date(mut self, value: NaiveDate) -> Self {
        self.authorized_date = Some(value);
        self
    }

    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    pub fn merchant_name(mut self, value: impl Into<String>) -> Self {
        self.merchant_name = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn pending(mut self, value: bool) -> Self {
        self.pending = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankTransactionPortalResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BankTransactionPortalResponseBuilder::id)
    /// - [`connection_id`](BankTransactionPortalResponseBuilder::connection_id)
    /// - [`account_id`](BankTransactionPortalResponseBuilder::account_id)
    /// - [`amount`](BankTransactionPortalResponseBuilder::amount)
    /// - [`date`](BankTransactionPortalResponseBuilder::date)
    /// - [`pending`](BankTransactionPortalResponseBuilder::pending)
    pub fn build(self) -> Result<BankTransactionPortalResponse, BuildError> {
        Ok(BankTransactionPortalResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            connection_id: self
                .connection_id
                .ok_or_else(|| BuildError::missing_field("connection_id"))?,
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            currency: self.currency,
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
            authorized_date: self.authorized_date,
            description: self.description,
            merchant_name: self.merchant_name,
            category: self.category,
            pending: self
                .pending
                .ok_or_else(|| BuildError::missing_field("pending"))?,
        })
    }
}
