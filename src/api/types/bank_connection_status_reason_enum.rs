pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BankConnectionStatusReasonEnum {
    ReauthRequired,
    BankActionRequired,
    NoAccounts,
    ConsentExpiring,
    RevokedByUser,
    GoneAtProvider,
    InstitutionUnsupported,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for BankConnectionStatusReasonEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::ReauthRequired => serializer.serialize_str("reauth_required"),
            Self::BankActionRequired => serializer.serialize_str("bank_action_required"),
            Self::NoAccounts => serializer.serialize_str("no_accounts"),
            Self::ConsentExpiring => serializer.serialize_str("consent_expiring"),
            Self::RevokedByUser => serializer.serialize_str("revoked_by_user"),
            Self::GoneAtProvider => serializer.serialize_str("gone_at_provider"),
            Self::InstitutionUnsupported => serializer.serialize_str("institution_unsupported"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for BankConnectionStatusReasonEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "reauth_required" => Ok(Self::ReauthRequired),
            "bank_action_required" => Ok(Self::BankActionRequired),
            "no_accounts" => Ok(Self::NoAccounts),
            "consent_expiring" => Ok(Self::ConsentExpiring),
            "revoked_by_user" => Ok(Self::RevokedByUser),
            "gone_at_provider" => Ok(Self::GoneAtProvider),
            "institution_unsupported" => Ok(Self::InstitutionUnsupported),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for BankConnectionStatusReasonEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReauthRequired => write!(f, "reauth_required"),
            Self::BankActionRequired => write!(f, "bank_action_required"),
            Self::NoAccounts => write!(f, "no_accounts"),
            Self::ConsentExpiring => write!(f, "consent_expiring"),
            Self::RevokedByUser => write!(f, "revoked_by_user"),
            Self::GoneAtProvider => write!(f, "gone_at_provider"),
            Self::InstitutionUnsupported => write!(f, "institution_unsupported"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
