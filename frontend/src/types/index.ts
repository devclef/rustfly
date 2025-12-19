// Core data types matching the backend Rust structures
export interface Account {
  id: number;
  name: string;
  account_type: AccountType;
  currency_code: string;
  current_balance: number;
  include_net_worth: boolean;
}

export interface Transaction {
  id: number;
  date: string;
  amount: number;
  currency_code: string;
  source_account_id?: number;
  destination_account_id?: number;
  category?: string;
  description: string;
}

export interface NetWorthPoint {
  date: string;
  value: number;
  currency_code: string;
  account_breakdown: Record<number, number>;
}

export interface ReportConfig {
  selected_accounts: number[];
  date_range: DateRange;
  base_currency: string;
  report_type: ReportType;
}

export interface DateRange {
  start: string;
  end: string;
}

export enum AccountType {
  Asset = 'asset',
  Expense = 'expense',
  Revenue = 'revenue',
  Liability = 'liability',
}

export enum ReportType {
  NetWorth = 'net_worth',
  IncomeExpenses = 'income_expenses',
  CategoryBreakdown = 'category_breakdown',
  BalanceHistory = 'balance_history',
}

// API response types
export interface ApiResponse<T> {
  data: T;
  success: boolean;
  message?: string;
}

export interface ErrorResponse {
  error_code: string;
  message: string;
  details?: string | Record<string, unknown>;
  suggested_actions: string[];
  timestamp: string;
  correlation_id?: string;
  retry_after?: number;
  field?: string;
  service?: string;
  operation?: string;
}

// UI state types
export interface LoadingState {
  isLoading: boolean;
  error?: string | undefined;
}

export interface AppState {
  accounts: Account[];
  selectedAccounts: number[];
  dateRange: DateRange;
  baseCurrency: string;
  loading: LoadingState;
}