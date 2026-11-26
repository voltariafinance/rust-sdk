pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightBalance {
    /// First day every summed account covers; null when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<NaiveDate>,
    /// Last day; before the period end when a bank stopped sharing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<NaiveDate>,
    /// Average daily total balance of current and savings accounts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub average: Option<String>,
    /// Lowest day.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lowest: Option<BankInsightLowestBalance>,
    /// Negative days in the 30 days up to the end.
    #[serde(rename = "negative_days_30")]
    #[serde(default)]
    pub negative_days30: BankInsightDayCount,
    /// Negative days from start to end.
    #[serde(default)]
    pub negative_days_period: BankInsightDayCount,
    /// Current or savings accounts left out: no dated balance read.
    #[serde(default)]
    pub accounts_without_balance: Vec<String>,
}

impl BankInsightBalance {
    pub fn builder() -> BankInsightBalanceBuilder {
        <BankInsightBalanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightBalanceBuilder {
    start: Option<NaiveDate>,
    end: Option<NaiveDate>,
    average: Option<String>,
    lowest: Option<BankInsightLowestBalance>,
    negative_days30: Option<BankInsightDayCount>,
    negative_days_period: Option<BankInsightDayCount>,
    accounts_without_balance: Option<Vec<String>>,
}

impl BankInsightBalanceBuilder {
    pub fn start(mut self, value: NaiveDate) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: NaiveDate) -> Self {
        self.end = Some(value);
        self
    }

    pub fn average(mut self, value: impl Into<String>) -> Self {
        self.average = Some(value.into());
        self
    }

    pub fn lowest(mut self, value: BankInsightLowestBalance) -> Self {
        self.lowest = Some(value);
        self
    }

    pub fn negative_days30(mut self, value: BankInsightDayCount) -> Self {
        self.negative_days30 = Some(value);
        self
    }

    pub fn negative_days_period(mut self, value: BankInsightDayCount) -> Self {
        self.negative_days_period = Some(value);
        self
    }

    pub fn accounts_without_balance(mut self, value: Vec<String>) -> Self {
        self.accounts_without_balance = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightBalance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`negative_days30`](BankInsightBalanceBuilder::negative_days30)
    /// - [`negative_days_period`](BankInsightBalanceBuilder::negative_days_period)
    /// - [`accounts_without_balance`](BankInsightBalanceBuilder::accounts_without_balance)
    pub fn build(self) -> Result<BankInsightBalance, BuildError> {
        Ok(BankInsightBalance {
            start: self.start,
            end: self.end,
            average: self.average,
            lowest: self.lowest,
            negative_days30: self
                .negative_days30
                .ok_or_else(|| BuildError::missing_field("negative_days30"))?,
            negative_days_period: self
                .negative_days_period
                .ok_or_else(|| BuildError::missing_field("negative_days_period"))?,
            accounts_without_balance: self
                .accounts_without_balance
                .ok_or_else(|| BuildError::missing_field("accounts_without_balance"))?,
        })
    }
}
