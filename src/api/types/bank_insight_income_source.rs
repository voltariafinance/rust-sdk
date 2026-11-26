pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightIncomeSource {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Payer, as the bank names it.
    #[serde(default)]
    pub name: String,
    /// Plaid's detailed category of the latest payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Total from this payer divided by the months of the period.
    #[serde(default)]
    pub average_monthly: String,
    /// Date of the latest payment.
    #[serde(default)]
    pub last_received: NaiveDate,
    /// Months of the period with at least one payment.
    #[serde(default)]
    pub months_received: i64,
    /// Months in the period.
    #[serde(default)]
    pub months_total: i64,
    /// Smallest payment in the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lowest_amount: Option<String>,
    /// Largest payment in the period.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highest_amount: Option<String>,
}

impl BankInsightIncomeSource {
    pub fn builder() -> BankInsightIncomeSourceBuilder {
        <BankInsightIncomeSourceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightIncomeSourceBuilder {
    figure: Option<String>,
    name: Option<String>,
    category: Option<String>,
    average_monthly: Option<String>,
    last_received: Option<NaiveDate>,
    months_received: Option<i64>,
    months_total: Option<i64>,
    lowest_amount: Option<String>,
    highest_amount: Option<String>,
}

impl BankInsightIncomeSourceBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn average_monthly(mut self, value: impl Into<String>) -> Self {
        self.average_monthly = Some(value.into());
        self
    }

    pub fn last_received(mut self, value: NaiveDate) -> Self {
        self.last_received = Some(value);
        self
    }

    pub fn months_received(mut self, value: i64) -> Self {
        self.months_received = Some(value);
        self
    }

    pub fn months_total(mut self, value: i64) -> Self {
        self.months_total = Some(value);
        self
    }

    pub fn lowest_amount(mut self, value: impl Into<String>) -> Self {
        self.lowest_amount = Some(value.into());
        self
    }

    pub fn highest_amount(mut self, value: impl Into<String>) -> Self {
        self.highest_amount = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BankInsightIncomeSource`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightIncomeSourceBuilder::figure)
    /// - [`name`](BankInsightIncomeSourceBuilder::name)
    /// - [`average_monthly`](BankInsightIncomeSourceBuilder::average_monthly)
    /// - [`last_received`](BankInsightIncomeSourceBuilder::last_received)
    /// - [`months_received`](BankInsightIncomeSourceBuilder::months_received)
    /// - [`months_total`](BankInsightIncomeSourceBuilder::months_total)
    pub fn build(self) -> Result<BankInsightIncomeSource, BuildError> {
        Ok(BankInsightIncomeSource {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            category: self.category,
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
            last_received: self
                .last_received
                .ok_or_else(|| BuildError::missing_field("last_received"))?,
            months_received: self
                .months_received
                .ok_or_else(|| BuildError::missing_field("months_received"))?,
            months_total: self
                .months_total
                .ok_or_else(|| BuildError::missing_field("months_total"))?,
            lowest_amount: self.lowest_amount,
            highest_amount: self.highest_amount,
        })
    }
}
