pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightIncome {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Money in from payers labelled as income or paying in 3 of the last 6 months, in the period.
    #[serde(default)]
    pub total: String,
    /// Income divided by the months of the period.
    #[serde(default)]
    pub average_monthly: String,
    /// Income as a percentage of money in; null with no money in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_of_money_in: Option<String>,
    /// True when income is below 50% of money in.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub low_coverage: Option<bool>,
    /// Payers of income in 3 of the last 6 months, largest first.
    #[serde(default)]
    pub sources: Vec<BankInsightIncomeSource>,
}

impl BankInsightIncome {
    pub fn builder() -> BankInsightIncomeBuilder {
        <BankInsightIncomeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightIncomeBuilder {
    figure: Option<String>,
    total: Option<String>,
    average_monthly: Option<String>,
    share_of_money_in: Option<String>,
    low_coverage: Option<bool>,
    sources: Option<Vec<BankInsightIncomeSource>>,
}

impl BankInsightIncomeBuilder {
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

    pub fn share_of_money_in(mut self, value: impl Into<String>) -> Self {
        self.share_of_money_in = Some(value.into());
        self
    }

    pub fn low_coverage(mut self, value: bool) -> Self {
        self.low_coverage = Some(value);
        self
    }

    pub fn sources(mut self, value: Vec<BankInsightIncomeSource>) -> Self {
        self.sources = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightIncome`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightIncomeBuilder::figure)
    /// - [`total`](BankInsightIncomeBuilder::total)
    /// - [`average_monthly`](BankInsightIncomeBuilder::average_monthly)
    /// - [`sources`](BankInsightIncomeBuilder::sources)
    pub fn build(self) -> Result<BankInsightIncome, BuildError> {
        Ok(BankInsightIncome {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            total: self
                .total
                .ok_or_else(|| BuildError::missing_field("total"))?,
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
            share_of_money_in: self.share_of_money_in,
            low_coverage: self.low_coverage,
            sources: self
                .sources
                .ok_or_else(|| BuildError::missing_field("sources"))?,
        })
    }
}
