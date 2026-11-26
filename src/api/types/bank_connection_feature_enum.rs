pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BankConnectionFeatureEnum {
    Transactions,
    Balance,
    Assets,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BankConnectionFeatureEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Transactions => serializer.serialize_str("transactions"),
            Self::Balance => serializer.serialize_str("balance"),
            Self::Assets => serializer.serialize_str("assets"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BankConnectionFeatureEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "transactions" => Ok(Self::Transactions),
            "balance" => Ok(Self::Balance),
            "assets" => Ok(Self::Assets),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BankConnectionFeatureEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transactions => write!(f, "transactions"),
            Self::Balance => write!(f, "balance"),
            Self::Assets => write!(f, "assets"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
