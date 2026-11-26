pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightOutgoings {
    /// Fixed plus flexible costs per month.
    #[serde(default)]
    pub average_monthly: String,
    /// Rent or mortgage, utilities, tax, insurance, loan and card payments.
    #[serde(default)]
    pub fixed: BankInsightCosts,
    /// All other money out.
    #[serde(default)]
    pub flexible: BankInsightCosts,
}

impl BankInsightOutgoings {
    pub fn builder() -> BankInsightOutgoingsBuilder {
        <BankInsightOutgoingsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightOutgoingsBuilder {
    average_monthly: Option<String>,
    fixed: Option<BankInsightCosts>,
    flexible: Option<BankInsightCosts>,
}

impl BankInsightOutgoingsBuilder {
    pub fn average_monthly(mut self, value: impl Into<String>) -> Self {
        self.average_monthly = Some(value.into());
        self
    }

    pub fn fixed(mut self, value: BankInsightCosts) -> Self {
        self.fixed = Some(value);
        self
    }

    pub fn flexible(mut self, value: BankInsightCosts) -> Self {
        self.flexible = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightOutgoings`].
    /// This method will fail if any of the following fields are not set:
    /// - [`average_monthly`](BankInsightOutgoingsBuilder::average_monthly)
    /// - [`fixed`](BankInsightOutgoingsBuilder::fixed)
    /// - [`flexible`](BankInsightOutgoingsBuilder::flexible)
    pub fn build(self) -> Result<BankInsightOutgoings, BuildError> {
        Ok(BankInsightOutgoings {
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
            fixed: self
                .fixed
                .ok_or_else(|| BuildError::missing_field("fixed"))?,
            flexible: self
                .flexible
                .ok_or_else(|| BuildError::missing_field("flexible"))?,
        })
    }
}
