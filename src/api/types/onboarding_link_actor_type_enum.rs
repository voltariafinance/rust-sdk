pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OnboardingLinkActorTypeEnum {
    Ops,
    PartnerUser,
    PartnerApi,
    Recipient,
    System,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OnboardingLinkActorTypeEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Ops => serializer.serialize_str("ops"),
            Self::PartnerUser => serializer.serialize_str("partner_user"),
            Self::PartnerApi => serializer.serialize_str("partner_api"),
            Self::Recipient => serializer.serialize_str("recipient"),
            Self::System => serializer.serialize_str("system"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OnboardingLinkActorTypeEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "ops" => Ok(Self::Ops),
            "partner_user" => Ok(Self::PartnerUser),
            "partner_api" => Ok(Self::PartnerApi),
            "recipient" => Ok(Self::Recipient),
            "system" => Ok(Self::System),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OnboardingLinkActorTypeEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ops => write!(f, "ops"),
            Self::PartnerUser => write!(f, "partner_user"),
            Self::PartnerApi => write!(f, "partner_api"),
            Self::Recipient => write!(f, "recipient"),
            Self::System => write!(f, "system"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
