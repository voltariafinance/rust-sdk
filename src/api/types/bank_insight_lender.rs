pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightLender {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Lender, as the bank names it.
    #[serde(default)]
    pub name: String,
    /// Plaid's detailed category of the latest payment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// Payments divided by the months of the period.
    #[serde(default)]
    pub average_monthly: String,
    /// Date of the latest payment.
    #[serde(default)]
    pub last_paid: NaiveDate,
}

impl BankInsightLender {
    pub fn builder() -> BankInsightLenderBuilder {
        <BankInsightLenderBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightLenderBuilder {
    figure: Option<String>,
    name: Option<String>,
    category: Option<String>,
    average_monthly: Option<String>,
    last_paid: Option<NaiveDate>,
}

impl BankInsightLenderBuilder {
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

    pub fn last_paid(mut self, value: NaiveDate) -> Self {
        self.last_paid = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightLender`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightLenderBuilder::figure)
    /// - [`name`](BankInsightLenderBuilder::name)
    /// - [`average_monthly`](BankInsightLenderBuilder::average_monthly)
    /// - [`last_paid`](BankInsightLenderBuilder::last_paid)
    pub fn build(self) -> Result<BankInsightLender, BuildError> {
        Ok(BankInsightLender {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            category: self.category,
            average_monthly: self
                .average_monthly
                .ok_or_else(|| BuildError::missing_field("average_monthly"))?,
            last_paid: self
                .last_paid
                .ok_or_else(|| BuildError::missing_field("last_paid"))?,
        })
    }
}
