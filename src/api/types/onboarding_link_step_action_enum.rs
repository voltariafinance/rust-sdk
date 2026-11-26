pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OnboardingLinkStepActionEnum {
    VerifyId,
    ConnectBank,
    ReconnectBank,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OnboardingLinkStepActionEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::VerifyId => serializer.serialize_str("verify_id"),
            Self::ConnectBank => serializer.serialize_str("connect_bank"),
            Self::ReconnectBank => serializer.serialize_str("reconnect_bank"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OnboardingLinkStepActionEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "verify_id" => Ok(Self::VerifyId),
            "connect_bank" => Ok(Self::ConnectBank),
            "reconnect_bank" => Ok(Self::ReconnectBank),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OnboardingLinkStepActionEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VerifyId => write!(f, "verify_id"),
            Self::ConnectBank => write!(f, "connect_bank"),
            Self::ReconnectBank => write!(f, "reconnect_bank"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
