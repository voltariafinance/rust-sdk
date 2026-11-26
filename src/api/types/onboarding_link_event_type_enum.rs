pub use crate::prelude::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum OnboardingLinkEventTypeEnum {
    Created,
    EmailSent,
    ReminderSent,
    FirstOpened,
    StepStarted,
    StepCompleted,
    IdDeclined,
    Completed,
    Cancelled,
    Expired,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for OnboardingLinkEventTypeEnum {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Created => serializer.serialize_str("created"),
            Self::EmailSent => serializer.serialize_str("email_sent"),
            Self::ReminderSent => serializer.serialize_str("reminder_sent"),
            Self::FirstOpened => serializer.serialize_str("first_opened"),
            Self::StepStarted => serializer.serialize_str("step_started"),
            Self::StepCompleted => serializer.serialize_str("step_completed"),
            Self::IdDeclined => serializer.serialize_str("id_declined"),
            Self::Completed => serializer.serialize_str("completed"),
            Self::Cancelled => serializer.serialize_str("cancelled"),
            Self::Expired => serializer.serialize_str("expired"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for OnboardingLinkEventTypeEnum {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "created" => Ok(Self::Created),
            "email_sent" => Ok(Self::EmailSent),
            "reminder_sent" => Ok(Self::ReminderSent),
            "first_opened" => Ok(Self::FirstOpened),
            "step_started" => Ok(Self::StepStarted),
            "step_completed" => Ok(Self::StepCompleted),
            "id_declined" => Ok(Self::IdDeclined),
            "completed" => Ok(Self::Completed),
            "cancelled" => Ok(Self::Cancelled),
            "expired" => Ok(Self::Expired),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for OnboardingLinkEventTypeEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Created => write!(f, "created"),
            Self::EmailSent => write!(f, "email_sent"),
            Self::ReminderSent => write!(f, "reminder_sent"),
            Self::FirstOpened => write!(f, "first_opened"),
            Self::StepStarted => write!(f, "step_started"),
            Self::StepCompleted => write!(f, "step_completed"),
            Self::IdDeclined => write!(f, "id_declined"),
            Self::Completed => write!(f, "completed"),
            Self::Cancelled => write!(f, "cancelled"),
            Self::Expired => write!(f, "expired"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
