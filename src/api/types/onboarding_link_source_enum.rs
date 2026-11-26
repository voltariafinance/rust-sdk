pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OnboardingLinkSourceEnum {
    Console,
    PartnerPortal,
    PartnerApi,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OnboardingLinkSourceEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Console => serializer.serialize_str("console"),
            Self::PartnerPortal => serializer.serialize_str("partner_portal"),
            Self::PartnerApi => serializer.serialize_str("partner_api"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OnboardingLinkSourceEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "console" => Ok(Self::Console),
            "partner_portal" => Ok(Self::PartnerPortal),
            "partner_api" => Ok(Self::PartnerApi),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OnboardingLinkSourceEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Console => write!(f, "console"),
            Self::PartnerPortal => write!(f, "partner_portal"),
            Self::PartnerApi => write!(f, "partner_api"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
