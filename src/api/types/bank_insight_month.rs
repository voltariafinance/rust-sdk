pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightMonth {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Calendar month.
    #[serde(default)]
    pub month: String,
    /// First day counted.
    #[serde(default)]
    pub start: NaiveDate,
    /// Last day counted.
    #[serde(default)]
    pub end: NaiveDate,
    /// True when the period covers only part of the month.
    #[serde(default)]
    pub partial: bool,
    /// Income.
    #[serde(default)]
    pub income: String,
    /// Fixed costs.
    #[serde(default)]
    pub fixed: String,
    /// Flexible costs.
    #[serde(default)]
    pub flexible: String,
    /// Income minus fixed and flexible costs.
    #[serde(default)]
    pub affordability: String,
    /// Lowest total balance; null outside the balance window.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lowest_balance: Option<BankInsightLowestBalance>,
}

impl BankInsightMonth {
    pub fn builder() -> BankInsightMonthBuilder {
        <BankInsightMonthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightMonthBuilder {
    figure: Option<String>,
    month: Option<String>,
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
    partial: Option<bool>,
    income: Option<String>,
    fixed: Option<String>,
    flexible: Option<String>,
    affordability: Option<String>,
    lowest_balance: Option<BankInsightLowestBalance>,
}

impl BankInsightMonthBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn month(mut self, value: impl Into<String>) -> Self {
        self.month = Some(value.into());
        self
    }

    pub fn start(mut self, value: NaiveDate) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: NaiveDate) -> Self {
        self.end = Some(value);
        self
    }

    pub fn partial(mut self, value: bool) -> Self {
        self.partial = Some(value);
        self
    }

    pub fn income(mut self, value: impl Into<String>) -> Self {
        self.income = Some(value.into());
        self
    }

    pub fn fixed(mut self, value: impl Into<String>) -> Self {
        self.fixed = Some(value.into());
        self
    }

    pub fn flexible(mut self, value: impl Into<String>) -> Self {
        self.flexible = Some(value.into());
        self
    }

    pub fn affordability(mut self, value: impl Into<String>) -> Self {
        self.affordability = Some(value.into());
        self
    }

    pub fn lowest_balance(mut self, value: BankInsightLowestBalance) -> Self {
        self.lowest_balance = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightMonth`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightMonthBuilder::figure)
    /// - [`month`](BankInsightMonthBuilder::month)
    /// - [`start`](BankInsightMonthBuilder::start)
    /// - [`end`](BankInsightMonthBuilder::end)
    /// - [`partial`](BankInsightMonthBuilder::partial)
    /// - [`income`](BankInsightMonthBuilder::income)
    /// - [`fixed`](BankInsightMonthBuilder::fixed)
    /// - [`flexible`](BankInsightMonthBuilder::flexible)
    /// - [`affordability`](BankInsightMonthBuilder::affordability)
    pub fn build(self) -> Result<BankInsightMonth, BuildError> {
        Ok(BankInsightMonth {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            month: self
                .month
                .ok_or_else(|| BuildError::missing_field("month"))?,
            start: self
                .start
                .ok_or_else(|| BuildError::missing_field("start"))?,
            end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
            partial: self
                .partial
                .ok_or_else(|| BuildError::missing_field("partial"))?,
            income: self
                .income
                .ok_or_else(|| BuildError::missing_field("income"))?,
            fixed: self
                .fixed
                .ok_or_else(|| BuildError::missing_field("fixed"))?,
            flexible: self
                .flexible
                .ok_or_else(|| BuildError::missing_field("flexible"))?,
            affordability: self
                .affordability
                .ok_or_else(|| BuildError::missing_field("affordability"))?,
            lowest_balance: self.lowest_balance,
        })
    }
}
