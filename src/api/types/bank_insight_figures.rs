pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct BankInsightFigures {
    /// Months the period covers; the divisor for monthly averages.
    #[serde(default)]
    pub month_count: String,
    /// Money in on current and savings accounts, without transfers between the client's accounts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub money_in: Option<BankInsightMoneyIn>,
    /// Income.
    #[serde(default)]
    pub income: BankInsightIncome,
    /// Money in that is not income.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_money_in: Option<BankInsightMoneyIn>,
    /// Fixed and flexible costs.
    #[serde(default)]
    pub outgoings: BankInsightOutgoings,
    /// Average monthly income minus fixed and flexible costs.
    #[serde(default)]
    pub affordability: String,
    /// Average monthly money in minus money out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub money_in_minus_out: Option<String>,
    /// Each month of the period.
    #[serde(default)]
    pub months: Vec<BankInsightMonth>,
    /// Total balance figures.
    #[serde(default)]
    pub balance: BankInsightBalance,
    /// Existing debt.
    #[serde(default)]
    pub debt: BankInsightDebt,
    /// All six markers.
    #[serde(default)]
    pub risk_markers: Vec<BankInsightRiskMarker>,
    /// Top recurring payments.
    #[serde(default)]
    pub recurring: BankInsightRecurring,
    /// Individual clients only; null for companies.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub financial_difficulty: Option<BankInsightFinancialDifficulty>,
    /// Accounts counted.
    #[serde(default)]
    pub accounts: Vec<BankInsightAccount>,
}

impl BankInsightFigures {
    pub fn builder() -> BankInsightFiguresBuilder {
        <BankInsightFiguresBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BankInsightFiguresBuilder {
    month_count: Option<String>,
    money_in: Option<BankInsightMoneyIn>,
    income: Option<BankInsightIncome>,
    other_money_in: Option<BankInsightMoneyIn>,
    outgoings: Option<BankInsightOutgoings>,
    affordability: Option<String>,
    money_in_minus_out: Option<String>,
    months: Option<Vec<BankInsightMonth>>,
    balance: Option<BankInsightBalance>,
    debt: Option<BankInsightDebt>,
    risk_markers: Option<Vec<BankInsightRiskMarker>>,
    recurring: Option<BankInsightRecurring>,
    financial_difficulty: Option<BankInsightFinancialDifficulty>,
    accounts: Option<Vec<BankInsightAccount>>,
}

impl BankInsightFiguresBuilder {
    pub fn month_count(mut self, value: impl Into<String>) -> Self {
        self.month_count = Some(value.into());
        self
    }

    pub fn money_in(mut self, value: BankInsightMoneyIn) -> Self {
        self.money_in = Some(value);
        self
    }

    pub fn income(mut self, value: BankInsightIncome) -> Self {
        self.income = Some(value);
        self
    }

    pub fn other_money_in(mut self, value: BankInsightMoneyIn) -> Self {
        self.other_money_in = Some(value);
        self
    }

    pub fn outgoings(mut self, value: BankInsightOutgoings) -> Self {
        self.outgoings = Some(value);
        self
    }

    pub fn affordability(mut self, value: impl Into<String>) -> Self {
        self.affordability = Some(value.into());
        self
    }

    pub fn money_in_minus_out(mut self, value: impl Into<String>) -> Self {
        self.money_in_minus_out = Some(value.into());
        self
    }

    pub fn months(mut self, value: Vec<BankInsightMonth>) -> Self {
        self.months = Some(value);
        self
    }

    pub fn balance(mut self, value: BankInsightBalance) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn debt(mut self, value: BankInsightDebt) -> Self {
        self.debt = Some(value);
        self
    }

    pub fn risk_markers(mut self, value: Vec<BankInsightRiskMarker>) -> Self {
        self.risk_markers = Some(value);
        self
    }

    pub fn recurring(mut self, value: BankInsightRecurring) -> Self {
        self.recurring = Some(value);
        self
    }

    pub fn financial_difficulty(mut self, value: BankInsightFinancialDifficulty) -> Self {
        self.financial_difficulty = Some(value);
        self
    }

    pub fn accounts(mut self, value: Vec<BankInsightAccount>) -> Self {
        self.accounts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`BankInsightFigures`].
    /// This method will fail if any of the following fields are not set:
    /// - [`month_count`](BankInsightFiguresBuilder::month_count)
    /// - [`income`](BankInsightFiguresBuilder::income)
    /// - [`outgoings`](BankInsightFiguresBuilder::outgoings)
    /// - [`affordability`](BankInsightFiguresBuilder::affordability)
    /// - [`months`](BankInsightFiguresBuilder::months)
    /// - [`balance`](BankInsightFiguresBuilder::balance)
    /// - [`debt`](BankInsightFiguresBuilder::debt)
    /// - [`risk_markers`](BankInsightFiguresBuilder::risk_markers)
    /// - [`recurring`](BankInsightFiguresBuilder::recurring)
    /// - [`accounts`](BankInsightFiguresBuilder::accounts)
    pub fn build(self) -> Result<BankInsightFigures, BuildError> {
        Ok(BankInsightFigures {
            month_count: self
                .month_count
                .ok_or_else(|| BuildError::missing_field("month_count"))?,
            money_in: self.money_in,
            income: self
                .income
                .ok_or_else(|| BuildError::missing_field("income"))?,
            other_money_in: self.other_money_in,
            outgoings: self
                .outgoings
                .ok_or_else(|| BuildError::missing_field("outgoings"))?,
            affordability: self
                .affordability
                .ok_or_else(|| BuildError::missing_field("affordability"))?,
            money_in_minus_out: self.money_in_minus_out,
            months: self
                .months
                .ok_or_else(|| BuildError::missing_field("months"))?,
            balance: self
                .balance
                .ok_or_else(|| BuildError::missing_field("balance"))?,
            debt: self.debt.ok_or_else(|| BuildError::missing_field("debt"))?,
            risk_markers: self
                .risk_markers
                .ok_or_else(|| BuildError::missing_field("risk_markers"))?,
            recurring: self
                .recurring
                .ok_or_else(|| BuildError::missing_field("recurring"))?,
            financial_difficulty: self.financial_difficulty,
            accounts: self
                .accounts
                .ok_or_else(|| BuildError::missing_field("accounts"))?,
        })
    }
}
