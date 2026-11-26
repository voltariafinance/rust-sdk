pub use crate::prelude::*;

/// Bank insights as the partner sees them.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BankInsightPortalResponse {
    /// Client id.
    #[serde(default)]
    pub client_id: String,
    /// When the insights were last calculated.
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub calculated_at: DateTime<FixedOffset>,
    /// Whether any connection still shares data.
    #[serde(default)]
    pub sharing: bool,
    /// Date the figures are as of: the last sync when nothing shares.
    #[serde(default)]
    pub as_of: NaiveDate,
    /// Date of the earliest transaction.
    #[serde(default)]
    pub history_start: NaiveDate,
    /// Days of history up to the calculation.
    #[serde(default)]
    pub history_days: i64,
    /// Date from which there is enough history.
    #[serde(default)]
    pub insights_start: NaiveDate,
    /// False until there are 30 days of history.
    #[serde(default)]
    pub ready: bool,
    /// First day of the period.
    #[serde(default)]
    pub period_start: NaiveDate,
    /// Last day of the period.
    #[serde(default)]
    pub period_end: NaiveDate,
    /// Currency of every amount.
    pub currency: CurrencyEnum,
    /// Date of the exchange rates used; null when nothing was converted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fx_rate_date: Option<NaiveDate>,
    /// Rate used per converted currency.
    #[serde(default)]
    pub fx_rates: HashMap<String, String>,
    /// Currencies left out of the figures: no exchange rate.
    #[serde(default)]
    pub unconverted_currencies: Vec<String>,
    /// The insights; null until ready.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figures: Option<BankInsightFigures>,
}

impl BankInsightPortalResponse {
    pub fn builder() -> BankInsightPortalResponseBuilder {
        <BankInsightPortalResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightPortalResponseBuilder {
    client_id: Option<String>,
    calculated_at: Option<DateTime<FixedOffset>>,
    sharing: Option<bool>,
    as_of: Option<NaiveDate>,
    history_start: Option<NaiveDate>,
    history_days: Option<i64>,
    insights_start: Option<NaiveDate>,
    ready: Option<bool>,
    period_start: Option<NaiveDate>,
    period_end: Option<NaiveDate>,
    currency: Option<CurrencyEnum>,
    fx_rate_date: Option<NaiveDate>,
    fx_rates: Option<HashMap<String, String>>,
    unconverted_currencies: Option<Vec<String>>,
    figures: Option<BankInsightFigures>,
}

impl BankInsightPortalResponseBuilder {
    pub fn client_id(mut self, value: impl Into<String>) -> Self {
        self.client_id = Some(value.into());
        self
    }

    pub fn calculated_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.calculated_at = Some(value);
        self
    }

    pub fn sharing(mut self, value: bool) -> Self {
        self.sharing = Some(value);
        self
    }

    pub fn as_of(mut self, value: NaiveDate) -> Self {
        self.as_of = Some(value);
        self
    }

    pub fn history_start(mut self, value: NaiveDate) -> Self {
        self.history_start = Some(value);
        self
    }

    pub fn history_days(mut self, value: i64) -> Self {
        self.history_days = Some(value);
        self
    }

    pub fn insights_start(mut self, value: NaiveDate) -> Self {
        self.insights_start = Some(value);
        self
    }

    pub fn ready(mut self, value: bool) -> Self {
        self.ready = Some(value);
        self
    }

    pub fn period_start(mut self, value: NaiveDate) -> Self {
        self.period_start = Some(value);
        self
    }

    pub fn period_end(mut self, value: NaiveDate) -> Self {
        self.period_end = Some(value);
        self
    }

    pub fn currency(mut self, value: CurrencyEnum) -> Self {
        self.currency = Some(value);
        self
    }

    pub fn fx_rate_date(mut self, value: NaiveDate) -> Self {
        self.fx_rate_date = Some(value);
        self
    }

    pub fn fx_rates(mut self, value: HashMap<String, String>) -> Self {
        self.fx_rates = Some(value);
        self
    }

    pub fn unconverted_currencies(mut self, value: Vec<String>) -> Self {
        self.unconverted_currencies = Some(value);
        self
    }

    pub fn figures(mut self, value: BankInsightFigures) -> Self {
        self.figures = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightPortalResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`client_id`](BankInsightPortalResponseBuilder::client_id)
    /// - [`calculated_at`](BankInsightPortalResponseBuilder::calculated_at)
    /// - [`sharing`](BankInsightPortalResponseBuilder::sharing)
    /// - [`as_of`](BankInsightPortalResponseBuilder::as_of)
    /// - [`history_start`](BankInsightPortalResponseBuilder::history_start)
    /// - [`history_days`](BankInsightPortalResponseBuilder::history_days)
    /// - [`insights_start`](BankInsightPortalResponseBuilder::insights_start)
    /// - [`ready`](BankInsightPortalResponseBuilder::ready)
    /// - [`period_start`](BankInsightPortalResponseBuilder::period_start)
    /// - [`period_end`](BankInsightPortalResponseBuilder::period_end)
    /// - [`currency`](BankInsightPortalResponseBuilder::currency)
    /// - [`fx_rates`](BankInsightPortalResponseBuilder::fx_rates)
    /// - [`unconverted_currencies`](BankInsightPortalResponseBuilder::unconverted_currencies)
    pub fn build(self) -> Result<BankInsightPortalResponse, BuildError> {
        Ok(BankInsightPortalResponse {
            client_id: self
                .client_id
                .ok_or_else(|| BuildError::missing_field("client_id"))?,
            calculated_at: self
                .calculated_at
                .ok_or_else(|| BuildError::missing_field("calculated_at"))?,
            sharing: self
                .sharing
                .ok_or_else(|| BuildError::missing_field("sharing"))?,
            as_of: self
                .as_of
                .ok_or_else(|| BuildError::missing_field("as_of"))?,
            history_start: self
                .history_start
                .ok_or_else(|| BuildError::missing_field("history_start"))?,
            history_days: self
                .history_days
                .ok_or_else(|| BuildError::missing_field("history_days"))?,
            insights_start: self
                .insights_start
                .ok_or_else(|| BuildError::missing_field("insights_start"))?,
            ready: self
                .ready
                .ok_or_else(|| BuildError::missing_field("ready"))?,
            period_start: self
                .period_start
                .ok_or_else(|| BuildError::missing_field("period_start"))?,
            period_end: self
                .period_end
                .ok_or_else(|| BuildError::missing_field("period_end"))?,
            currency: self
                .currency
                .ok_or_else(|| BuildError::missing_field("currency"))?,
            fx_rate_date: self.fx_rate_date,
            fx_rates: self
                .fx_rates
                .ok_or_else(|| BuildError::missing_field("fx_rates"))?,
            unconverted_currencies: self
                .unconverted_currencies
                .ok_or_else(|| BuildError::missing_field("unconverted_currencies"))?,
            figures: self.figures,
        })
    }
}
