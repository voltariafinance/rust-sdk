pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightDebt {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Sum of the lenders' monthly payments.
    #[serde(default)]
    pub total_monthly: String,
    /// Lenders paid.
    #[serde(default)]
    pub lender_count: i64,
    /// Largest first.
    #[serde(default)]
    pub lenders: Vec<BankInsightLender>,
}

impl BankInsightDebt {
    pub fn builder() -> BankInsightDebtBuilder {
        <BankInsightDebtBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightDebtBuilder {
    figure: Option<String>,
    total_monthly: Option<String>,
    lender_count: Option<i64>,
    lenders: Option<Vec<BankInsightLender>>,
}

impl BankInsightDebtBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn total_monthly(mut self, value: impl Into<String>) -> Self {
        self.total_monthly = Some(value.into());
        self
    }

    pub fn lender_count(mut self, value: i64) -> Self {
        self.lender_count = Some(value);
        self
    }

    pub fn lenders(mut self, value: Vec<BankInsightLender>) -> Self {
        self.lenders = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightDebt`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightDebtBuilder::figure)
    /// - [`total_monthly`](BankInsightDebtBuilder::total_monthly)
    /// - [`lender_count`](BankInsightDebtBuilder::lender_count)
    /// - [`lenders`](BankInsightDebtBuilder::lenders)
    pub fn build(self) -> Result<BankInsightDebt, BuildError> {
        Ok(BankInsightDebt {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            total_monthly: self
                .total_monthly
                .ok_or_else(|| BuildError::missing_field("total_monthly"))?,
            lender_count: self
                .lender_count
                .ok_or_else(|| BuildError::missing_field("lender_count"))?,
            lenders: self
                .lenders
                .ok_or_else(|| BuildError::missing_field("lenders"))?,
        })
    }
}
