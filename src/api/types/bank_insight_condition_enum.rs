pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BankInsightConditionEnum {
    ReturnedDirectDebit,
    DebtCollection,
    NegativeBalance,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BankInsightConditionEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ReturnedDirectDebit => serializer.serialize_str("returned_direct_debit"),
            Self::DebtCollection => serializer.serialize_str("debt_collection"),
            Self::NegativeBalance => serializer.serialize_str("negative_balance"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BankInsightConditionEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "returned_direct_debit" => Ok(Self::ReturnedDirectDebit),
            "debt_collection" => Ok(Self::DebtCollection),
            "negative_balance" => Ok(Self::NegativeBalance),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BankInsightConditionEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReturnedDirectDebit => write!(f, "returned_direct_debit"),
            Self::DebtCollection => write!(f, "debt_collection"),
            Self::NegativeBalance => write!(f, "negative_balance"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
