pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightAccount {
    /// Account id.
    #[serde(default)]
    pub account_id: String,
    /// Bank name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub institution_name: Option<String>,
    /// Account name as the bank shows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Last characters of the account number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    /// ISO currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Date of its earliest transaction; null with none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history_start: Option<NaiveDate>,
    /// Last day its transactions were synced.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced: Option<NaiveDate>,
    /// Counted in the balance figures.
    #[serde(default)]
    pub in_balance: bool,
}

impl BankInsightAccount {
    pub fn builder() -> BankInsightAccountBuilder {
        <BankInsightAccountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightAccountBuilder {
    account_id: Option<String>,
    institution_name: Option<String>,
    name: Option<String>,
    mask: Option<String>,
    currency: Option<String>,
    history_start: Option<NaiveDate>,
    last_synced: Option<NaiveDate>,
    in_balance: Option<bool>,
}

impl BankInsightAccountBuilder {
    pub fn account_id(mut self, value: impl Into<String>) -> Self {
        self.account_id = Some(value.into());
        self
    }

    pub fn institution_name(mut self, value: impl Into<String>) -> Self {
        self.institution_name = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn mask(mut self, value: impl Into<String>) -> Self {
        self.mask = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn history_start(mut self, value: NaiveDate) -> Self {
        self.history_start = Some(value);
        self
    }

    pub fn last_synced(mut self, value: NaiveDate) -> Self {
        self.last_synced = Some(value);
        self
    }

    pub fn in_balance(mut self, value: bool) -> Self {
        self.in_balance = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightAccount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`account_id`](BankInsightAccountBuilder::account_id)
    /// - [`in_balance`](BankInsightAccountBuilder::in_balance)
    pub fn build(self) -> Result<BankInsightAccount, BuildError> {
        Ok(BankInsightAccount {
            account_id: self
                .account_id
                .ok_or_else(|| BuildError::missing_field("account_id"))?,
            institution_name: self.institution_name,
            name: self.name,
            mask: self.mask,
            currency: self.currency,
            history_start: self.history_start,
            last_synced: self.last_synced,
            in_balance: self
                .in_balance
                .ok_or_else(|| BuildError::missing_field("in_balance"))?,
        })
    }
}
