pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankInsightRiskMarker {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Risk marker.
    pub marker: BankInsightMarkerEnum,
    /// Transactions.
    #[serde(default)]
    pub count: i64,
    /// Their total, as a positive amount.
    #[serde(default)]
    pub amount: String,
    /// Amount as a percentage of income; null with no income.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub income_share: Option<String>,
}

impl BankInsightRiskMarker {
    pub fn builder() -> BankInsightRiskMarkerBuilder {
        <BankInsightRiskMarkerBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightRiskMarkerBuilder {
    figure: Option<String>,
    marker: Option<BankInsightMarkerEnum>,
    count: Option<i64>,
    amount: Option<String>,
    income_share: Option<String>,
}

impl BankInsightRiskMarkerBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn marker(mut self, value: BankInsightMarkerEnum) -> Self {
        self.marker = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn income_share(mut self, value: impl Into<String>) -> Self {
        self.income_share = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BankInsightRiskMarker`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightRiskMarkerBuilder::figure)
    /// - [`marker`](BankInsightRiskMarkerBuilder::marker)
    /// - [`count`](BankInsightRiskMarkerBuilder::count)
    /// - [`amount`](BankInsightRiskMarkerBuilder::amount)
    pub fn build(self) -> Result<BankInsightRiskMarker, BuildError> {
        Ok(BankInsightRiskMarker {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            marker: self
                .marker
                .ok_or_else(|| BuildError::missing_field("marker"))?,
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            income_share: self.income_share,
        })
    }
}
