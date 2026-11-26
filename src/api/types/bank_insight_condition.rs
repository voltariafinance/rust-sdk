pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankInsightCondition {
    /// Key of this figure; its transactions are listed under this key.
    #[serde(default)]
    pub figure: String,
    /// Condition checked.
    pub condition: BankInsightConditionEnum,
    /// Whether it holds.
    #[serde(default)]
    pub met: bool,
}

impl BankInsightCondition {
    pub fn builder() -> BankInsightConditionBuilder {
        <BankInsightConditionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightConditionBuilder {
    figure: Option<String>,
    condition: Option<BankInsightConditionEnum>,
    met: Option<bool>,
}

impl BankInsightConditionBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn condition(mut self, value: BankInsightConditionEnum) -> Self {
        self.condition = Some(value);
        self
    }

    pub fn met(mut self, value: bool) -> Self {
        self.met = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightCondition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`figure`](BankInsightConditionBuilder::figure)
    /// - [`condition`](BankInsightConditionBuilder::condition)
    /// - [`met`](BankInsightConditionBuilder::met)
    pub fn build(self) -> Result<BankInsightCondition, BuildError> {
        Ok(BankInsightCondition {
            figure: self
                .figure
                .ok_or_else(|| BuildError::missing_field("figure"))?,
            condition: self
                .condition
                .ok_or_else(|| BuildError::missing_field("condition"))?,
            met: self.met.ok_or_else(|| BuildError::missing_field("met"))?,
        })
    }
}
