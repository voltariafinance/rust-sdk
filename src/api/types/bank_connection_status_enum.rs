pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BankConnectionStatusEnum {
    Active,
    LoginRequired,
    PendingExpiration,
    Revoked,
    Removed,
    Unsupported,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BankConnectionStatusEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Active => serializer.serialize_str("active"),
            Self::LoginRequired => serializer.serialize_str("login_required"),
            Self::PendingExpiration => serializer.serialize_str("pending_expiration"),
            Self::Revoked => serializer.serialize_str("revoked"),
            Self::Removed => serializer.serialize_str("removed"),
            Self::Unsupported => serializer.serialize_str("unsupported"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BankConnectionStatusEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "active" => Ok(Self::Active),
            "login_required" => Ok(Self::LoginRequired),
            "pending_expiration" => Ok(Self::PendingExpiration),
            "revoked" => Ok(Self::Revoked),
            "removed" => Ok(Self::Removed),
            "unsupported" => Ok(Self::Unsupported),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BankConnectionStatusEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Active => write!(f, "active"),
            Self::LoginRequired => write!(f, "login_required"),
            Self::PendingExpiration => write!(f, "pending_expiration"),
            Self::Revoked => write!(f, "revoked"),
            Self::Removed => write!(f, "removed"),
            Self::Unsupported => write!(f, "unsupported"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
