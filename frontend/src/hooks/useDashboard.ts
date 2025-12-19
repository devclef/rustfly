import { useState, useEffect, useCallback } from 'react';
import { useAppState } from './useAppState';
import { useApi } from './useApi';
import { apiRequest } from '@/services/api';
import { NetWorthPoint, ReportType } from '@/types';

interface DashboardStats {
  netWorth: {
    value: number;
    currency: string;
    isLoading: boolean;
    trend?: { value: number; isPositive: boolean };
  };
  monthlyIncome: {
    value: number;
    currency: string;
    isLoading: boolean;
    trend?: { value: number; isPositive: boolean };
  };
  monthlyExpenses: {
    value: number;
    currency: string;
    isLoading: boolean;
    trend?: { value: number; isPositive: boolean };
  };
  activeAccounts: {
    value: number;
    isLoading: boolean;
  };
}

interface DashboardData {
  netWorthHistory: NetWorthPoint[];
  recentTransactions: any[];
}

export const useDashboard = () => {
  const { selectedAccounts, dateRange, baseCurrency } = useAppState();
  const [stats, setStats] = useState<DashboardStats>({
    netWorth: { value: 0, currency: baseCurrency, isLoading: true },
    monthlyIncome: { value: 0, currency: baseCurrency, isLoading: true },
    monthlyExpenses: { value: 0, currency: baseCurrency, isLoading: true },
    activeAccounts: { value: 0, isLoading: true },
  });
  
  const [selectedReportType, setSelectedReportType] = useState<ReportType>(ReportType.NetWorth);
  const [autoRefresh, setAutoRefresh] = useState(false);
  const [refreshInterval, setRefreshInterval] = useState(30000); // 30 seconds

  // Fetch dashboard data
  const fetchDashboardData = useCallback(async (): Promise<DashboardData> => {
    const [netWorthResponse, transactionsResponse] = await Promise.all([
      apiRequest({
        method: 'GET',
        url: '/reports/networth',
        params: {
          accounts: selectedAccounts.join(','),
          start_date: dateRange.start,
          end_date: dateRange.end,
          currency: baseCurrency,
        },
      }),
      apiRequest({
        method: 'GET',
        url: '/transactions/recent',
        params: {
          limit: 10,
          accounts: selectedAccounts.join(','),
        },
      }),
    ]);

    return {
      netWorthHistory: Array.isArray(netWorthResponse.data) ? netWorthResponse.data : [],
      recentTransactions: Array.isArray(transactionsResponse.data) ? transactionsResponse.data : [],
    };
  }, [selectedAccounts, dateRange, baseCurrency]);

  const { data: dashboardData, loading: dashboardLoading, error: dashboardError, refetch } = useApi(
    fetchDashboardData,
    [selectedAccounts, dateRange, baseCurrency]
  );

  // Calculate stats from dashboard data
  useEffect(() => {
    if (!dashboardData) {
      setStats({
        netWorth: { value: 0, currency: baseCurrency, isLoading: dashboardLoading },
        monthlyIncome: { value: 0, currency: baseCurrency, isLoading: dashboardLoading },
        monthlyExpenses: { value: 0, currency: baseCurrency, isLoading: dashboardLoading },
        activeAccounts: { value: selectedAccounts.length, isLoading: false },
      });
      return;
    }

    const { netWorthHistory } = dashboardData;
    
    // Calculate current net worth
    const lastPoint = netWorthHistory[netWorthHistory.length - 1];
    const currentNetWorth = lastPoint ? lastPoint.value : 0;

    // Calculate net worth trend (comparing to previous period)
    let netWorthTrend: { value: number; isPositive: boolean } | undefined;
    const secondLastPoint = netWorthHistory[netWorthHistory.length - 2];
    if (netWorthHistory.length >= 2 && secondLastPoint) {
      const previousValue = secondLastPoint.value;
      const change = ((currentNetWorth - previousValue) / Math.abs(previousValue)) * 100;
      netWorthTrend = {
        value: Math.abs(change),
        isPositive: change >= 0,
      };
    }

    // TODO: Calculate monthly income and expenses from transaction data
    // For now, using placeholder values
    const monthlyIncome = 5000; // Placeholder
    const monthlyExpenses = 3500; // Placeholder

    setStats({
      netWorth: {
        value: currentNetWorth,
        currency: baseCurrency,
        isLoading: dashboardLoading,
        ...(netWorthTrend && { trend: netWorthTrend }),
      },
      monthlyIncome: {
        value: monthlyIncome,
        currency: baseCurrency,
        isLoading: dashboardLoading,
      },
      monthlyExpenses: {
        value: monthlyExpenses,
        currency: baseCurrency,
        isLoading: dashboardLoading,
      },
      activeAccounts: {
        value: selectedAccounts.length,
        isLoading: false,
      },
    });
  }, [dashboardData, dashboardLoading, baseCurrency, selectedAccounts.length]);

  // Auto-refresh functionality
  useEffect(() => {
    if (!autoRefresh) return;

    const interval = setInterval(() => {
      refetch();
    }, refreshInterval);

    return () => clearInterval(interval);
  }, [autoRefresh, refreshInterval, refetch]);

  const toggleAutoRefresh = useCallback(() => {
    setAutoRefresh(prev => !prev);
  }, []);

  const updateRefreshInterval = useCallback((interval: number) => {
    setRefreshInterval(interval);
  }, []);

  return {
    stats,
    dashboardData,
    dashboardLoading,
    dashboardError,
    selectedReportType,
    setSelectedReportType,
    autoRefresh,
    toggleAutoRefresh,
    refreshInterval,
    updateRefreshInterval,
    refetch,
  };
};