pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankConnectionAccountResponseBase {
    /// Account id.
    #[serde(default)]
    pub id: String,
    /// Account name as the bank shows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The bank's formal name for the account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub official_name: Option<String>,
    /// Last characters of the account number; not always the last four digits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mask: Option<String>,
    /// Account type, such as depository or credit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    /// Account subtype, such as checking or savings.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtype: Option<String>,
    /// ISO currency code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Posted balance as last reported by the bank; pending transactions are not included.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_balance: Option<String>,
    /// Amount available to spend.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub available_balance: Option<String>,
    /// When the balance was last read at the bank.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_updated_at: Option<DateTime<FixedOffset>>,
}

impl BankConnectionAccountResponseBase {
    pub fn builder() -> BankConnectionAccountResponseBaseBuilder {
        <BankConnectionAccountResponseBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankConnectionAccountResponseBaseBuilder {
    id: Option<String>,
    name: Option<String>,
    official_name: Option<String>,
    mask: Option<String>,
    r#type: Option<String>,
    subtype: Option<String>,
    currency: Option<String>,
    current_balance: Option<String>,
    available_balance: Option<String>,
    balance_updated_at: Option<DateTime<FixedOffset>>,
}

impl BankConnectionAccountResponseBaseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn official_name(mut self, value: impl Into<String>) -> Self {
        self.official_name = Some(value.into());
        self
    }

    pub fn mask(mut self, value: impl Into<String>) -> Self {
        self.mask = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn subtype(mut self, value: impl Into<String>) -> Self {
        self.subtype = Some(value.into());
        self
    }

    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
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

    pub fn balance_updated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.balance_updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankConnectionAccountResponseBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BankConnectionAccountResponseBaseBuilder::id)
    pub fn build(self) -> Result<BankConnectionAccountResponseBase, BuildError> {
        Ok(BankConnectionAccountResponseBase {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name,
            official_name: self.official_name,
            mask: self.mask,
            r#type: self.r#type,
            subtype: self.subtype,
            currency: self.currency,
            current_balance: self.current_balance,
            available_balance: self.available_balance,
            balance_updated_at: self.balance_updated_at,
        })
    }
}
