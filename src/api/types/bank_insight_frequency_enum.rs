pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BankInsightFrequencyEnum {
    Weekly,
    FourWeekly,
    Monthly,
    Irregular,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BankInsightFrequencyEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Weekly => serializer.serialize_str("weekly"),
            Self::FourWeekly => serializer.serialize_str("four_weekly"),
            Self::Monthly => serializer.serialize_str("monthly"),
            Self::Irregular => serializer.serialize_str("irregular"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BankInsightFrequencyEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "weekly" => Ok(Self::Weekly),
            "four_weekly" => Ok(Self::FourWeekly),
            "monthly" => Ok(Self::Monthly),
            "irregular" => Ok(Self::Irregular),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BankInsightFrequencyEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Weekly => write!(f, "weekly"),
            Self::FourWeekly => write!(f, "four_weekly"),
            Self::Monthly => write!(f, "monthly"),
            Self::Irregular => write!(f, "irregular"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
