pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightLowestBalance {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Lowest total balance.
    #[serde(default)]
    pub amount: String,
    /// Day of the lowest balance.
    #[serde(default)]
    pub date: NaiveDate,
}

impl BankInsightLowestBalance {
    pub fn builder() -> BankInsightLowestBalanceBuilder {
        <BankInsightLowestBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightLowestBalanceBuilder {
    figure: Option<String>,
    amount: Option<String>,
    date: Option<NaiveDate>,
}

impl BankInsightLowestBalanceBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn date(mut self, value: NaiveDate) -> Self {
        self.date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightLowestBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightLowestBalanceBuilder::figure)
    /// - [`amount`](BankInsightLowestBalanceBuilder::amount)
    /// - [`date`](BankInsightLowestBalanceBuilder::date)
    pub fn build(self) -> Result<BankInsightLowestBalance, BuildError> {
        Ok(BankInsightLowestBalance {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            date: self.date.ok_or_else(|| BuildError::missing_field("date"))?,
        })
    }
}
