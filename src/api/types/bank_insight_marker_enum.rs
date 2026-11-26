pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BankInsightMarkerEnum {
    Gambling,
    PaydayLoans,
    ReturnedDirectDebits,
    BankCharges,
    CashWithdrawals,
    DebtCollection,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BankInsightMarkerEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Gambling => serializer.serialize_str("gambling"),
            Self::PaydayLoans => serializer.serialize_str("payday_loans"),
            Self::ReturnedDirectDebits => serializer.serialize_str("returned_direct_debits"),
            Self::BankCharges => serializer.serialize_str("bank_charges"),
            Self::CashWithdrawals => serializer.serialize_str("cash_withdrawals"),
            Self::DebtCollection => serializer.serialize_str("debt_collection"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BankInsightMarkerEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "gambling" => Ok(Self::Gambling),
            "payday_loans" => Ok(Self::PaydayLoans),
            "returned_direct_debits" => Ok(Self::ReturnedDirectDebits),
            "bank_charges" => Ok(Self::BankCharges),
            "cash_withdrawals" => Ok(Self::CashWithdrawals),
            "debt_collection" => Ok(Self::DebtCollection),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BankInsightMarkerEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Gambling => write!(f, "gambling"),
            Self::PaydayLoans => write!(f, "payday_loans"),
            Self::ReturnedDirectDebits => write!(f, "returned_direct_debits"),
            Self::BankCharges => write!(f, "bank_charges"),
            Self::CashWithdrawals => write!(f, "cash_withdrawals"),
            Self::DebtCollection => write!(f, "debt_collection"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
