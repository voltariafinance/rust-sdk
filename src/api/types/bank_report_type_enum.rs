pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BankReportTypeEnum {
    #[serde(rename = "asset_report")]
    AssetReport,
}
impl fmt::Display for BankReportTypeEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::AssetReport => "asset_report",
        };
        write!(f, "{}", s)
    }
}
