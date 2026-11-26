pub use crate::prelude::*;

/// A report as partners see it.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankReportPortalResponse {
    /// Report id.
    #[serde(default)]
    pub id: String,
    /// Client the report is about.
    #[serde(default)]
    pub client_id: String,
    /// Kind of report. One of the following: asset_report
    pub report_type: BankReportTypeEnum,
    /// pending while the provider builds it. One of the following: pending, ready, failed
    pub status: BankReportStatusEnum,
    /// Days of history the report covers.
    #[serde(default)]
    pub days_requested: i64,
    /// Temporary link to the report PDF, once it is ready.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_url: Option<String>,
    /// When the provider finished the report; the PDF is available once status is ready.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ready_at: Option<DateTime<FixedOffset>>,
    /// When the report was requested.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub created_at: DateTime<FixedOffset>,
}

impl BankReportPortalResponse {
    pub fn builder() -> BankReportPortalResponseBuilder {
        <BankReportPortalResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankReportPortalResponseBuilder {
    id: Option<String>,
    client_id: Option<String>,
    report_type: Option<BankReportTypeEnum>,
    status: Option<BankReportStatusEnum>,
    days_requested: Option<i64>,
    file_url: Option<String>,
    ready_at: Option<DateTime<FixedOffset>>,
    created_at: Option<DateTime<FixedOffset>>,
}

impl BankReportPortalResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn report_type(mut self, value: BankReportTypeEnum) -> Self {
        self.report_type = Some(value);
        self
    }

    pub fn status(mut self, value: BankReportStatusEnum) -> Self {
        self.status = Some(value);
        self
    }

    pub fn days_requested(mut self, value: i64) -> Self {
        self.days_requested = Some(value);
        self
    }

    pub fn file_url(mut self, value: impl Into<String>) -> Self {
        self.file_url = Some(value.into());
        self
    }

    pub fn ready_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.ready_at = Some(value);
        self
    }

    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankReportPortalResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](BankReportPortalResponseBuilder::id)
    /// - [`client_id`](BankReportPortalResponseBuilder::client_id)
    /// - [`report_type`](BankReportPortalResponseBuilder::report_type)
    /// - [`status`](BankReportPortalResponseBuilder::status)
    /// - [`days_requested`](BankReportPortalResponseBuilder::days_requested)
    /// - [`created_at`](BankReportPortalResponseBuilder::created_at)
    pub fn build(self) -> Result<BankReportPortalResponse, BuildError> {
        Ok(BankReportPortalResponse {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            report_type: self
                .report_type
                .ok_or_else(|| BuildError::missing_field("report_type"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            days_requested: self
                .days_requested
                .ok_or_else(|| BuildError::missing_field("days_requested"))?,
            file_url: self.file_url,
            ready_at: self.ready_at,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
        })
    }
}
