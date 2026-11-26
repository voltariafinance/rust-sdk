pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightDayCount {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Days with a negative total balance.
    #[serde(default)]
    pub count: i64,
}

impl BankInsightDayCount {
    pub fn builder() -> BankInsightDayCountBuilder {
        <BankInsightDayCountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightDayCountBuilder {
    figure: Option<String>,
    count: Option<i64>,
}

impl BankInsightDayCountBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightDayCount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightDayCountBuilder::figure)
    /// - [`count`](BankInsightDayCountBuilder::count)
    pub fn build(self) -> Result<BankInsightDayCount, BuildError> {
        Ok(BankInsightDayCount {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            count: self
                .count
                .ok_or_else(|| BuildError::missing_field("count"))?,
        })
    }
}
