import { useState, useEffect, useCallback } from 'react';
import { NetWorthPoint, DateRange } from '../types';
import { reportsApi } from '../services/endpoints';

interface UseNetWorthChartOptions {
  selectedAccounts: number[];
  dateRange: DateRange;
  baseCurrency: string;
  autoRefresh?: boolean;
  refreshInterval?: number;
}

interface UseNetWorthChartReturn {
  data: NetWorthPoint[];
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
  lastUpdated: Date | null;
}

export const useNetWorthChart = ({
  selectedAccounts,
  dateRange,
  baseCurrency,
  autoRefresh = false,
  refreshInterval = 300000, // 5 minutes
}: UseNetWorthChartOptions): UseNetWorthChartReturn => {
  const [data, setData] = useState<NetWorthPoint[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [lastUpdated, setLastUpdated] = useState<Date | null>(null);

  const fetchData = useCallback(async () => {
    if (selectedAccounts.length === 0) {
      setData([]);
      setError(null);
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const response = await reportsApi.getNetWorth({
        selectedAccounts,
        dateRange,
        baseCurrency,
      });

      if (response.success) {
        setData(response.data);
        setLastUpdated(new Date());
      } else {
        setError(response.message || 'Failed to fetch net worth data');
      }
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'An unexpected error occurred';
      setError(errorMessage);
      console.error('Error fetching net worth data:', err);
    } finally {
      setLoading(false);
    }
  }, [selectedAccounts, dateRange, baseCurrency]);

  // Initial data fetch and dependency updates
  useEffect(() => {
    fetchData();
  }, [fetchData]);

  // Auto-refresh functionality
  useEffect(() => {
    if (!autoRefresh) return;

    const interval = setInterval(fetchData, refreshInterval);
    return () => clearInterval(interval);
  }, [autoRefresh, refreshInterval, fetchData]);

  return {
    data,
    loading,
    error,
    refresh: fetchData,
    lastUpdated,
  };
};

// Hook for managing chart interactions and state
interface UseChartInteractionsReturn {
  selectedDataPoint: NetWorthPoint | null;
  setSelectedDataPoint: (point: NetWorthPoint | null) => void;
  isZoomed: boolean;
  zoomRange: { start: number; end: number } | null;
  handleZoom: (start: number, end: number) => void;
  resetZoom: () => void;
}

export const useChartInteractions = (): UseChartInteractionsReturn => {
  const [selectedDataPoint, setSelectedDataPoint] = useState<NetWorthPoint | null>(null);
  const [isZoomed, setIsZoomed] = useState(false);
  const [zoomRange, setZoomRange] = useState<{ start: number; end: number } | null>(null);

  const handleZoom = useCallback((start: number, end: number) => {
    setZoomRange({ start, end });
    setIsZoomed(true);
  }, []);

  const resetZoom = useCallback(() => {
    setZoomRange(null);
    setIsZoomed(false);
  }, []);

  return {
    selectedDataPoint,
    setSelectedDataPoint,
    isZoomed,
    zoomRange,
    handleZoom,
    resetZoom,
  };
};

// Hook for income vs expenses data
interface UseIncomeExpensesChartOptions {
  selectedAccounts: number[];
  dateRange: DateRange;
  baseCurrency: string;
}

interface UseIncomeExpensesChartReturn {
  data: {
    income: { date: string; amount: number }[];
    expenses: { date: string; amount: number }[];
  };
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
}

export const useIncomeExpensesChart = ({
  selectedAccounts,
  dateRange,
  baseCurrency,
}: UseIncomeExpensesChartOptions): UseIncomeExpensesChartReturn => {
  const [data, setData] = useState<{
    income: { date: string; amount: number }[];
    expenses: { date: string; amount: number }[];
  }>({ income: [], expenses: [] });
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fetchData = useCallback(async () => {
    if (selectedAccounts.length === 0) {
      setData({ income: [], expenses: [] });
      setError(null);
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const response = await reportsApi.getIncomeExpenses({
        selectedAccounts,
        dateRange,
        baseCurrency,
      });

      if (response.success) {
        setData(response.data);
      } else {
        setError(response.message || 'Failed to fetch income/expenses data');
      }
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'An unexpected error occurred';
      setError(errorMessage);
      console.error('Error fetching income/expenses data:', err);
    } finally {
      setLoading(false);
    }
  }, [selectedAccounts, dateRange, baseCurrency]);

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  return {
    data,
    loading,
    error,
    refresh: fetchData,
  };
};

// Hook for category breakdown data
interface UseCategoryBreakdownChartOptions {
  selectedAccounts: number[];
  dateRange: DateRange;
  baseCurrency: string;
}

interface UseCategoryBreakdownChartReturn {
  data: { name: string; amount: number; percentage: number }[];
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
}

export const useCategoryBreakdownChart = ({
  selectedAccounts,
  dateRange,
  baseCurrency,
}: UseCategoryBreakdownChartOptions): UseCategoryBreakdownChartReturn => {
  const [data, setData] = useState<{ name: string; amount: number; percentage: number }[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fetchData = useCallback(async () => {
    if (selectedAccounts.length === 0) {
      setData([]);
      setError(null);
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const response = await reportsApi.getCategoryBreakdown({
        selectedAccounts,
        dateRange,
        baseCurrency,
      });

      if (response.success) {
        setData(response.data.categories);
      } else {
        setError(response.message || 'Failed to fetch category breakdown data');
      }
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'An unexpected error occurred';
      setError(errorMessage);
      console.error('Error fetching category breakdown data:', err);
    } finally {
      setLoading(false);
    }
  }, [selectedAccounts, dateRange, baseCurrency]);

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  return {
    data,
    loading,
    error,
    refresh: fetchData,
  };
};

// Hook for balance history data
interface UseBalanceHistoryChartOptions {
  selectedAccounts: number[];
  dateRange: DateRange;
  baseCurrency: string;
}

interface UseBalanceHistoryChartReturn {
  data: { id: number; name: string; history: { date: string; balance: number }[] }[];
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
}

export const useBalanceHistoryChart = ({
  selectedAccounts,
  dateRange,
  baseCurrency,
}: UseBalanceHistoryChartOptions): UseBalanceHistoryChartReturn => {
  const [data, setData] = useState<{ id: number; name: string; history: { date: string; balance: number }[] }[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const fetchData = useCallback(async () => {
    if (selectedAccounts.length === 0) {
      setData([]);
      setError(null);
      return;
    }

    setLoading(true);
    setError(null);

    try {
      const response = await reportsApi.getBalanceHistory({
        selectedAccounts,
        dateRange,
        baseCurrency,
      });

      if (response.success) {
        setData(response.data.accounts);
      } else {
        setError(response.message || 'Failed to fetch balance history data');
      }
    } catch (err) {
      const errorMessage = err instanceof Error ? err.message : 'An unexpected error occurred';
      setError(errorMessage);
      console.error('Error fetching balance history data:', err);
    } finally {
      setLoading(false);
    }
  }, [selectedAccounts, dateRange, baseCurrency]);

  useEffect(() => {
    fetchData();
  }, [fetchData]);

  return {
    data,
    loading,
    error,
    refresh: fetchData,
  };
};