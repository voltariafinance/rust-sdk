pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankTransactionTotal {
    /// ISO currency code; null when neither the transaction nor its account has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    /// Sum of the listed transactions in this currency: positive is money in, negative is money out.
    #[serde(default)]
    pub amount: String,
    /// Listed transactions in this currency.
    #[serde(default)]
    pub count: i64,
}

impl BankTransactionTotal {
    pub fn builder() -> BankTransactionTotalBuilder {
        <BankTransactionTotalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankTransactionTotalBuilder {
    currency: Option<String>,
    amount: Option<String>,
    count: Option<i64>,
}

impl BankTransactionTotalBuilder {
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currency = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankTransactionTotal`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](BankTransactionTotalBuilder::amount)
    /// - [`count`](BankTransactionTotalBuilder::count)
    pub fn build(self) -> Result<BankTransactionTotal, BuildError> {
        Ok(BankTransactionTotal {
            currency: self.currency,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
        })
    }
}
