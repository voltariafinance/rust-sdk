pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightRecurring {
    /// Up to 5 income sources, largest typical amount first.
    #[serde(default)]
    pub incoming: Vec<BankInsightRecurringPayment>,
    /// Up to 5 recurring payments out, largest typical amount first.
    #[serde(default)]
    pub outgoing: Vec<BankInsightRecurringPayment>,
}

impl BankInsightRecurring {
    pub fn builder() -> BankInsightRecurringBuilder {
        <BankInsightRecurringBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightRecurringBuilder {
    incoming: Option<Vec<BankInsightRecurringPayment>>,
    outgoing: Option<Vec<BankInsightRecurringPayment>>,
}

impl BankInsightRecurringBuilder {
    pub fn incoming(mut self, value: Vec<BankInsightRecurringPayment>) -> Self {
        self.incoming = Some(value);
        self
    }

    pub fn outgoing(mut self, value: Vec<BankInsightRecurringPayment>) -> Self {
        self.outgoing = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightRecurring`].
    /// This method will fail if any of the following fields are not set:
    /// - [`incoming`](BankInsightRecurringBuilder::incoming)
    /// - [`outgoing`](BankInsightRecurringBuilder::outgoing)
    pub fn build(self) -> Result<BankInsightRecurring, BuildError> {
        Ok(BankInsightRecurring {
            incoming: self
                .incoming
                .ok_or_else(|| BuildError::missing_field("incoming"))?,
            outgoing: self
                .outgoing
                .ok_or_else(|| BuildError::missing_field("outgoing"))?,
        })
    }
}
