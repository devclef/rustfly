import { useNavigate } from 'react-router-dom';
import { useAppState } from '@/hooks/useAppState';
import { useDashboard } from '@/hooks/useDashboard';
import DateRangeSelector from '@/components/DateRangeSelector';
import DashboardStats from '@/components/Dashboard/DashboardStats';
import ReportTypeSelector from '@/components/Dashboard/ReportTypeSelector';
import RefreshControls from '@/components/Dashboard/RefreshControls';
import NetWorthChart from '@/components/Charts/NetWorthChart';
import IncomeExpensesChart from '@/components/Charts/IncomeExpensesChart';
import CategoryBreakdownChart from '@/components/Charts/CategoryBreakdownChart';
import BalanceHistoryChart from '@/components/Charts/BalanceHistoryChart';
import LoadingSpinner from '@/components/Layout/LoadingSpinner';
import { ReportType } from '@/types';

const Dashboard = () => {
  const navigate = useNavigate();
  const { dateRange, setDateRange, baseCurrency } = useAppState();
  const {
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
  } = useDashboard();

  const renderSelectedChart = () => {
    if (dashboardLoading) {
      return (
        <div className="h-64 flex items-center justify-center border-2 border-dashed border-gray-300 rounded-lg">
          <div className="text-center">
            <LoadingSpinner size="lg" />
            <p className="mt-2 text-sm text-gray-500">Loading chart data...</p>
          </div>
        </div>
      );
    }

    if (dashboardError) {
      return (
        <div className="h-64 flex items-center justify-center border-2 border-dashed border-red-300 rounded-lg bg-red-50">
          <div className="text-center">
            <p className="text-red-600 font-medium">Error loading chart data</p>
            <p className="text-sm text-red-500 mt-1">{dashboardError}</p>
            <button
              onClick={refetch}
              className="mt-3 px-4 py-2 bg-red-600 text-white rounded-md hover:bg-red-700 transition-colors"
            >
              Try Again
            </button>
          </div>
        </div>
      );
    }

    const chartProps = {
      data: dashboardData?.netWorthHistory || [],
      loading: dashboardLoading,
      error: dashboardError,
      baseCurrency,
    };

    switch (selectedReportType) {
      case ReportType.NetWorth:
        return <NetWorthChart {...chartProps} />;
      case ReportType.IncomeExpenses:
        return <IncomeExpensesChart data={{ income: [], expenses: [] }} baseCurrency={baseCurrency} />;
      case ReportType.CategoryBreakdown:
        return <CategoryBreakdownChart data={[]} baseCurrency={baseCurrency} />;
      case ReportType.BalanceHistory:
        return <BalanceHistoryChart data={[]} baseCurrency={baseCurrency} />;
      default:
        return <NetWorthChart {...chartProps} />;
    }
  };

  const handleViewFullReport = () => {
    switch (selectedReportType) {
      case ReportType.NetWorth:
        navigate('/net-worth');
        break;
      case ReportType.IncomeExpenses:
      case ReportType.CategoryBreakdown:
      case ReportType.BalanceHistory:
        navigate('/reports');
        break;
      default:
        navigate('/reports');
    }
  };

  return (
    <div className="space-y-6">
      {/* Header with controls */}
      <div className="flex flex-col lg:flex-row lg:items-center lg:justify-between space-y-4 lg:space-y-0">
        <h1 className="text-2xl font-bold text-gray-900">Dashboard</h1>
        
        <div className="flex flex-col sm:flex-row space-y-4 sm:space-y-0 sm:space-x-4">
          <div className="w-full sm:w-64">
            <DateRangeSelector
              dateRange={dateRange}
              onChange={setDateRange}
            />
          </div>
        </div>
      </div>

      {/* Refresh controls */}
      <RefreshControls
        autoRefresh={autoRefresh}
        refreshInterval={refreshInterval}
        onToggleAutoRefresh={toggleAutoRefresh}
        onRefreshIntervalChange={updateRefreshInterval}
        onManualRefresh={refetch}
        isLoading={dashboardLoading}
      />

      {/* Quick stats cards */}
      <DashboardStats stats={stats} />

      {/* Report type selection */}
      <ReportTypeSelector
        selectedType={selectedReportType}
        onTypeChange={setSelectedReportType}
        isLoading={dashboardLoading}
      />

      {/* Selected chart */}
      <div className="bg-white rounded-lg shadow p-6">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-medium text-gray-900">
            {selectedReportType === ReportType.NetWorth && 'Net Worth Over Time'}
            {selectedReportType === ReportType.IncomeExpenses && 'Income vs Expenses'}
            {selectedReportType === ReportType.CategoryBreakdown && 'Category Breakdown'}
            {selectedReportType === ReportType.BalanceHistory && 'Balance History'}
          </h2>
          <button
            onClick={handleViewFullReport}
            className="px-4 py-2 text-sm font-medium text-blue-600 hover:text-blue-700 hover:bg-blue-50 rounded-md transition-colors"
          >
            View Full Report →
          </button>
        </div>
        {renderSelectedChart()}
      </div>

      {/* Recent transactions */}
      <div className="bg-white rounded-lg shadow p-6">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-medium text-gray-900">Recent Activity</h2>
          <button
            onClick={() => navigate('/reports')}
            className="px-4 py-2 text-sm font-medium text-blue-600 hover:text-blue-700 hover:bg-blue-50 rounded-md transition-colors"
          >
            View All →
          </button>
        </div>
        
        {dashboardLoading ? (
          <div className="space-y-3">
            {[1, 2, 3].map((i) => (
              <div key={i} className="flex items-center space-x-3 p-3 bg-gray-50 rounded-lg">
                <div className="w-8 h-8 bg-gray-200 rounded-full animate-pulse" />
                <div className="flex-1 space-y-1">
                  <div className="h-4 bg-gray-200 rounded animate-pulse" />
                  <div className="h-3 bg-gray-200 rounded w-1/2 animate-pulse" />
                </div>
                <div className="h-4 bg-gray-200 rounded w-16 animate-pulse" />
              </div>
            ))}
          </div>
        ) : dashboardData?.recentTransactions?.length ? (
          <div className="space-y-3">
            {dashboardData.recentTransactions.slice(0, 5).map((transaction: any, index: number) => (
              <div key={index} className="flex items-center space-x-3 p-3 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors">
                <div className="w-8 h-8 bg-blue-100 rounded-full flex items-center justify-center">
                  <span className="text-blue-600 text-xs">💳</span>
                </div>
                <div className="flex-1">
                  <p className="text-sm font-medium text-gray-900">
                    {transaction.description || 'Transaction'}
                  </p>
                  <p className="text-xs text-gray-500">
                    {transaction.date} • {transaction.category || 'Uncategorized'}
                  </p>
                </div>
                <div className={`text-sm font-medium ${
                  transaction.amount >= 0 ? 'text-green-600' : 'text-red-600'
                }`}>
                  {transaction.amount >= 0 ? '+' : ''}
                  {new Intl.NumberFormat('en-US', {
                    style: 'currency',
                    currency: transaction.currency_code || 'USD',
                  }).format(transaction.amount)}
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div className="text-center py-8 text-gray-500">
            <p>No recent transactions found</p>
            <p className="text-sm mt-1">Transactions will appear here once data is available</p>
          </div>
        )}
      </div>
    </div>
  );
};

export default Dashboard;