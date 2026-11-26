use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct BankConnectionsClient {
    pub http_client: HttpClient,
}

impl BankConnectionsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// The client's links, newest first; the url only while a link is pending. A finished link with duplicate_connection_id means the bank was already connected.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_client_bank_connection_links(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<BankConnectionLinkResponse>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-connections/links", client_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns a link to the bank connection flow for one of your clients, valid for 7 days. Show it in your app or send it by any channel; it opens in a new tab or window. List the client's connections first, so a broken one is refreshed instead of the same bank being connected again.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_client_bank_connection_link(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<BankConnectionLinkResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("v2/clients/{}/bank-connections/links", client_id),
                None,
                None,
                options,
            )
            .await
    }

    /// The client's connected banks with status, current balances and whether a refresh is needed, removed ones included.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_client_bank_connections(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<BankConnectionPortalResponse>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-connections", client_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Returns a link that repairs or renews the connection, or asks for data it does not share yet. Only when the connection's can_refresh is true.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn create_client_bank_connection_refresh_link(
        &self,
        client_id: &str,
        connection_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<BankConnectionLinkResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!(
                    "v2/clients/{}/bank-connections/{}/links",
                    client_id, connection_id
                ),
                None,
                None,
                options,
            )
            .await
    }

    /// Reports built from the client's bank connections, newest first.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_client_bank_reports(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<Vec<BankReportPortalResponse>, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-reports", client_id),
                None,
                None,
                options,
            )
            .await
    }

    /// One report with a temporary link to its PDF once it is ready.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_client_bank_report(
        &self,
        client_id: &str,
        report_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<BankReportPortalResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-reports/{}", client_id, report_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Income, costs, affordability, monthly figures, balance, debt, risk markers, recurring payments and, for individuals, financial difficulty, calculated from the client's connected banks.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn get_client_bank_insights(
        &self,
        client_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<BankInsightPortalResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-insights", client_id),
                None,
                None,
                options,
            )
            .await
    }

    /// The client's transactions, with totals per currency over every match. History a reconnect sent again is left out. Search with q=(description:contains:x||merchant_name:contains:x); money in or out with amount:gt:0 or amount:lt:0.
    ///
    /// # Arguments
    ///
    /// * `figure` - Only the transactions an insight figure was calculated from: the figure key the bank insights give, e.g. outgoings.fixed.rent_and_utilities.
    /// * `order_by` - Field to order the results by, e.g., 'date:desc' (the default)
    /// * `q` - Query string for filtering. Format: "field:operator:value;...". Supported fields: connection_id, account_id, amount, currency, date, authorized_date, description, merchant_name, category, pending. Supported operators: is, in, not_in, contains, not_contains, like, not_like, ilike, not_ilike, gt, gte, lt, lte, starts_with, ends_with, is_null, is_not_null.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_client_bank_transactions(
        &self,
        client_id: &str,
        request: &ListClientBankTransactionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<BankTransactionPageBankTransactionPortalResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-transactions", client_id),
                None,
                QueryBuilder::new()
                    .serialize("figure", request.figure.clone())
                    .int("page", request.page.clone())
                    .serialize("page_size", request.page_size.clone())
                    .serialize("order_by", request.order_by.clone())
                    .serialize("q", request.q.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Every transaction the filters match, as CSV. Each export is recorded for the client.
    ///
    /// # Arguments
    ///
    /// * `figure` - Only the transactions an insight figure was calculated from: the figure key the bank insights give, e.g. outgoings.fixed.rent_and_utilities.
    /// * `order_by` - Field to order the rows by, e.g., 'date:desc' (the default)
    /// * `q` - Query string for filtering. Format: "field:operator:value;...". Supported fields: connection_id, account_id, amount, currency, date, authorized_date, description, merchant_name, category, pending. Supported operators: is, in, not_in, contains, not_contains, like, not_like, ilike, not_ilike, gt, gte, lt, lte, starts_with, ends_with, is_null, is_not_null.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Text response
    pub async fn export_client_bank_transactions(
        &self,
        client_id: &str,
        request: &ExportClientBankTransactionsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<String, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-transactions/export", client_id),
                None,
                QueryBuilder::new()
                    .serialize("figure", request.figure.clone())
                    .serialize("order_by", request.order_by.clone())
                    .serialize("q", request.q.clone())
                    .build(),
                options,
            )
            .await
    }

    /// The daily balance readings of the client's accounts.
    ///
    /// # Arguments
    ///
    /// * `order_by` - Field to order the results by, e.g., 'checked_at:desc'
    /// * `q` - Query string for filtering. Format: "field:operator:value;...". Supported fields: account_id, currency, checked_at. Supported operators: is, in, not_in, contains, not_contains, like, not_like, ilike, not_ilike, gt, gte, lt, lte, starts_with, ends_with, is_null, is_not_null.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    pub async fn list_client_bank_balance_snapshots(
        &self,
        client_id: &str,
        request: &ListClientBankBalanceSnapshotsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<PaginatedResponseBankBalanceSnapshotPortalResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("v2/clients/{}/bank-balance-snapshots", client_id),
                None,
                QueryBuilder::new()
                    .int("page", request.page.clone())
                    .serialize("page_size", request.page_size.clone())
                    .serialize("order_by", request.order_by.clone())
                    .serialize("q", request.q.clone())
                    .build(),
                options,
            )
            .await
    }
}
