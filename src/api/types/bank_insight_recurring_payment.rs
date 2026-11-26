pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankInsightRecurringPayment {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Payer or payee, as the bank names it.
    #[serde(default)]
    pub name: String,
    /// How often it comes.
    pub frequency: BankInsightFrequencyEnum,
    /// Median amount, positive.
    #[serde(default)]
    pub typical_amount: String,
    /// Date of the latest one.
    #[serde(default)]
    pub last_date: NaiveDate,
}

impl BankInsightRecurringPayment {
    pub fn builder() -> BankInsightRecurringPaymentBuilder {
        <BankInsightRecurringPaymentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightRecurringPaymentBuilder {
    figure: Option<String>,
    name: Option<String>,
    frequency: Option<BankInsightFrequencyEnum>,
    typical_amount: Option<String>,
    last_date: Option<NaiveDate>,
}

impl BankInsightRecurringPaymentBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn frequency(mut self, value: BankInsightFrequencyEnum) -> Self {
        self.frequency = Some(value);
        self
    }

    pub fn typical_amount(mut self, value: impl Into<String>) -> Self {
        self.typical_amount = Some(value.into());
        self
    }

    pub fn last_date(mut self, value: NaiveDate) -> Self {
        self.last_date = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightRecurringPayment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightRecurringPaymentBuilder::figure)
    /// - [`name`](BankInsightRecurringPaymentBuilder::name)
    /// - [`frequency`](BankInsightRecurringPaymentBuilder::frequency)
    /// - [`typical_amount`](BankInsightRecurringPaymentBuilder::typical_amount)
    /// - [`last_date`](BankInsightRecurringPaymentBuilder::last_date)
    pub fn build(self) -> Result<BankInsightRecurringPayment, BuildError> {
        Ok(BankInsightRecurringPayment {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            frequency: self
                .frequency
                .ok_or_else(|| BuildError::missing_field("frequency"))?,
            typical_amount: self
                .typical_amount
                .ok_or_else(|| BuildError::missing_field("typical_amount"))?,
            last_date: self
                .last_date
                .ok_or_else(|| BuildError::missing_field("last_date"))?,
        })
    }
}
