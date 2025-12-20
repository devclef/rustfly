import { apiRequest } from './api';
import {
  Account,
  NetWorthPoint,
  DateRange,
  ApiResponse,
} from '@/types';

// Account endpoints
export const accountsApi = {
  // Get all accounts
  getAccounts: (): Promise<ApiResponse<Account[]>> =>
    apiRequest<Account[]>({
      method: 'GET',
      url: '/accounts',
    }),

  // Get account by ID
  getAccount: (id: number): Promise<ApiResponse<Account>> =>
    apiRequest<Account>({
      method: 'GET',
      url: `/accounts/${id}`,
    }),
};

// Report endpoints
export const reportsApi = {
  // Get net worth report
  getNetWorth: (config: {
    selectedAccounts: number[];
    dateRange: DateRange;
    baseCurrency?: string;
  }): Promise<ApiResponse<NetWorthPoint[]>> =>
    apiRequest<NetWorthPoint[]>({
      method: 'GET',
      url: '/reports/networth',
      params: {
        accounts: config.selectedAccounts.join(','),
        start_date: config.dateRange.start,
        end_date: config.dateRange.end,
        currency: config.baseCurrency,
      },
    }),

  // Get income vs expenses report
  getIncomeExpenses: (config: {
    selectedAccounts: number[];
    dateRange: DateRange;
    baseCurrency?: string;
  }): Promise<ApiResponse<{
    income: { date: string; amount: number }[];
    expenses: { date: string; amount: number }[];
  }>> =>
    apiRequest({
      method: 'GET',
      url: '/reports/income-expenses',
      params: {
        accounts: config.selectedAccounts.join(','),
        start_date: config.dateRange.start,
        end_date: config.dateRange.end,
        currency: config.baseCurrency,
      },
    }),

  // Get category breakdown report
  getCategoryBreakdown: (config: {
    selectedAccounts: number[];
    dateRange: DateRange;
    baseCurrency?: string;
  }): Promise<ApiResponse<{
    categories: { name: string; amount: number; percentage: number }[];
  }>> =>
    apiRequest({
      method: 'GET',
      url: '/reports/categories',
      params: {
        accounts: config.selectedAccounts.join(','),
        start_date: config.dateRange.start,
        end_date: config.dateRange.end,
        currency: config.baseCurrency,
      },
    }),

  // Get balance history report
  getBalanceHistory: (config: {
    selectedAccounts: number[];
    dateRange: DateRange;
    baseCurrency?: string;
  }): Promise<ApiResponse<{
    accounts: { id: number; name: string; history: { date: string; balance: number }[] }[];
  }>> =>
    apiRequest({
      method: 'GET',
      url: '/reports/balance-history',
      params: {
        accounts: config.selectedAccounts.join(','),
        start_date: config.dateRange.start,
        end_date: config.dateRange.end,
        currency: config.baseCurrency,
      },
    }),
};

// Configuration endpoints
export const configApi = {
  // Get user configuration
  getConfig: (): Promise<ApiResponse<{
    selectedAccounts: number[];
    baseCurrency: string;
    defaultDateRange: DateRange;
  }>> =>
    apiRequest({
      method: 'GET',
      url: '/config',
    }),

  // Update user configuration
  updateConfig: (config: {
    selectedAccounts?: number[];
    baseCurrency?: string;
    defaultDateRange?: DateRange;
  }): Promise<ApiResponse<void>> =>
    apiRequest({
      method: 'PUT',
      url: '/config',
      data: config,
    }),

  // Test database connection
  testDatabaseConnection: (connectionString: string): Promise<ApiResponse<{
    success: boolean;
    message: string;
  }>> =>
    apiRequest({
      method: 'POST',
      url: '/config/test-database',
      data: { connectionString },
    }),

  // Test API connection
  testApiConnection: (config: {
    baseUrl: string;
    apiKey: string;
  }): Promise<ApiResponse<{
    success: boolean;
    message: string;
  }>> =>
    apiRequest({
      method: 'POST',
      url: '/config/test-api',
      data: config,
    }),
};

// Health check endpoints
export const healthApi = {
  // Check application health
  getHealth: (): Promise<ApiResponse<{
    status: 'healthy' | 'unhealthy';
    database: 'connected' | 'disconnected';
    api: 'connected' | 'disconnected';
    cache: 'connected' | 'disconnected';
  }>> =>
    apiRequest({
      method: 'GET',
      url: '/health',
    }),

  // Get application metrics
  getMetrics: (): Promise<ApiResponse<{
    uptime: number;
    requests_total: number;
    active_connections: number;
    cache_hit_rate: number;
  }>> =>
    apiRequest({
      method: 'GET',
      url: '/metrics',
    }),
};
