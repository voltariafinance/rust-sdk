pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightCostCategory {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Cost category; sensitive spending is under other.
    #[serde(default)]
    pub category: String,
    /// Category total divided by the months of the period.
    #[serde(default)]
    pub average_monthly: String,
}

impl BankInsightCostCategory {
    pub fn builder() -> BankInsightCostCategoryBuilder {
        <BankInsightCostCategoryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightCostCategoryBuilder {
    figure: Option<String>,
    category: Option<String>,
    average_monthly: Option<String>,
}

impl BankInsightCostCategoryBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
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

    /// Consumes the builder and constructs a [`BankInsightCostCategory`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightCostCategoryBuilder::figure)
    /// - [`category`](BankInsightCostCategoryBuilder::category)
    /// - [`average_monthly`](BankInsightCostCategoryBuilder::average_monthly)
    pub fn build(self) -> Result<BankInsightCostCategory, BuildError> {
        Ok(BankInsightCostCategory {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            category: self
                .category
                .ok_or_else(|| BuildError::missing_field("category"))?,
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
        })
    }
}
