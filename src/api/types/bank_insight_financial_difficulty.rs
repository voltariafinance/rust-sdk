pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BankInsightFinancialDifficulty {
    /// True when any condition is met.
    #[serde(default)]
    pub raised: bool,
    /// All three conditions.
    #[serde(default)]
    pub conditions: Vec<BankInsightCondition>,
}

impl BankInsightFinancialDifficulty {
    pub fn builder() -> BankInsightFinancialDifficultyBuilder {
        <BankInsightFinancialDifficultyBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightFinancialDifficultyBuilder {
    raised: Option<bool>,
    conditions: Option<Vec<BankInsightCondition>>,
}

impl BankInsightFinancialDifficultyBuilder {
    pub fn raised(mut self, value: bool) -> Self {
        self.raised = Some(value);
        self
    }

    pub fn conditions(mut self, value: Vec<BankInsightCondition>) -> Self {
        self.conditions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightFinancialDifficulty`].
    /// This method will fail if any of the following fields are not set:
    /// - [`raised`](BankInsightFinancialDifficultyBuilder::raised)
    /// - [`conditions`](BankInsightFinancialDifficultyBuilder::conditions)
    pub fn build(self) -> Result<BankInsightFinancialDifficulty, BuildError> {
        Ok(BankInsightFinancialDifficulty {
            raised: self
                .raised
                .ok_or_else(|| BuildError::missing_field("raised"))?,
            conditions: self
                .conditions
                .ok_or_else(|| BuildError::missing_field("conditions"))?,
        })
    }
}
