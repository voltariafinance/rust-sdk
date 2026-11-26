pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightMoneyIn {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Total in the period.
    #[serde(default)]
    pub total: String,
    /// Total divided by the months of the period.
    #[serde(default)]
    pub average_monthly: String,
}

impl BankInsightMoneyIn {
    pub fn builder() -> BankInsightMoneyInBuilder {
        <BankInsightMoneyInBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightMoneyInBuilder {
    figure: Option<String>,
    total: Option<String>,
    average_monthly: Option<String>,
}

impl BankInsightMoneyInBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn total(mut self, value: impl Into<String>) -> Self {
        self.total = Some(value.into());
        self
    }

    pub fn average_monthly(mut self, value: impl Into<String>) -> Self {
        self.average_monthly = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BankInsightMoneyIn`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightMoneyInBuilder::figure)
    /// - [`total`](BankInsightMoneyInBuilder::total)
    /// - [`average_monthly`](BankInsightMoneyInBuilder::average_monthly)
    pub fn build(self) -> Result<BankInsightMoneyIn, BuildError> {
        Ok(BankInsightMoneyIn {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
        })
    }
}
