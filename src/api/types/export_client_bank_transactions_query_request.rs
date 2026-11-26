pub use crate::prelude::*;

/// Query parameters for export_client_bank_transactions
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExportClientBankTransactionsQueryRequest {
    /// Only the transactions an insight figure was calculated from: the figure key the bank insights give, e.g. outgoings.fixed.rent_and_utilities.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure: Option<String>,
    /// Field to order the rows by, e.g., 'date:desc' (the default)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order_by: Option<String>,
    /// Query string for filtering. Format: "field:operator:value;...". Supported fields: connection_id, account_id, amount, currency, date, authorized_date, description, merchant_name, category, pending. Supported operators: is, in, not_in, contains, not_contains, like, not_like, ilike, not_ilike, gt, gte, lt, lte, starts_with, ends_with, is_null, is_not_null.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
}

impl ExportClientBankTransactionsQueryRequest {
    pub fn builder() -> ExportClientBankTransactionsQueryRequestBuilder {
        <ExportClientBankTransactionsQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExportClientBankTransactionsQueryRequestBuilder {
    figure: Option<String>,
    order_by: Option<String>,
    q: Option<String>,
}

impl ExportClientBankTransactionsQueryRequestBuilder {
    pub fn figure(mut self, value: impl Into<String>) -> Self {
        self.figure = Some(value.into());
        self
    }

    pub fn order_by(mut self, value: impl Into<String>) -> Self {
        self.order_by = Some(value.into());
        self
    }

    pub fn q(mut self, value: impl Into<String>) -> Self {
        self.q = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ExportClientBankTransactionsQueryRequest`].
    pub fn build(self) -> Result<ExportClientBankTransactionsQueryRequest, BuildError> {
        Ok(ExportClientBankTransactionsQueryRequest {
            figure: self.figure,
            order_by: self.order_by,
            q: self.q,
        })
    }
}
