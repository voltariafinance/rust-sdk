pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightCosts {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Total divided by the months of the period.
    #[serde(default)]
    pub average_monthly: String,
    /// Per category, largest first.
    #[serde(default)]
    pub categories: Vec<BankInsightCostCategory>,
}

impl BankInsightCosts {
    pub fn builder() -> BankInsightCostsBuilder {
        <BankInsightCostsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightCostsBuilder {
    figure: Option<String>,
    average_monthly: Option<String>,
    categories: Option<Vec<BankInsightCostCategory>>,
}

impl BankInsightCostsBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn average_monthly(mut self, value: impl Into<String>) -> Self {
        self.average_monthly = Some(value.into());
        self
    }

    pub fn categories(mut self, value: Vec<BankInsightCostCategory>) -> Self {
        self.categories = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightCosts`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightCostsBuilder::figure)
    /// - [`average_monthly`](BankInsightCostsBuilder::average_monthly)
    /// - [`categories`](BankInsightCostsBuilder::categories)
    pub fn build(self) -> Result<BankInsightCosts, BuildError> {
        Ok(BankInsightCosts {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
            categories: self
                .categories
                .ok_or_else(|| BuildError::missing_field("categories"))?,
        })
    }
}
