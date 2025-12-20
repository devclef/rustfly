import React, { useState, useMemo, Suspense, lazy } from 'react';
import { useAppState } from '../hooks/useAppState';
import { usePerformance } from '../hooks/usePerformance';
import {
  useNetWorthChart,
  useIncomeExpensesChart,
  useCategoryBreakdownChart,
  useBalanceHistoryChart
} from '../hooks/useChartData';
import ProgressIndicator from '../components/Layout/ProgressIndicator';
import ErrorBoundary from '../components/Layout/ErrorBoundary';

// Lazy load chart components for better performance
const NetWorthChart = lazy(() => import('../components/Charts/NetWorthChart'));
const IncomeExpensesChart = lazy(() => import('../components/Charts/IncomeExpensesChart'));
const CategoryBreakdownChart = lazy(() => import('../components/Charts/CategoryBreakdownChart'));
const BalanceHistoryChart = lazy(() => import('../components/Charts/BalanceHistoryChart'));

type ReportType = 'networth' | 'income-expenses' | 'categories' | 'balance-history';

const Reports: React.FC = () => {
  const { selectedAccounts, dateRange, baseCurrency } = useAppState();
  const [activeReport, setActiveReport] = useState<ReportType>('networth');

  // Performance monitoring
  const { metrics } = usePerformance({
    componentName: 'Reports',
    trackMemory: true,
    logToConsole: import.meta.env.DEV,
  });

  // Fetch data for all reports using hooks
  const netWorth = useNetWorthChart({ selectedAccounts, dateRange, baseCurrency });
  const incomeExpenses = useIncomeExpensesChart({ selectedAccounts, dateRange, baseCurrency });
  const categoryBreakdown = useCategoryBreakdownChart({ selectedAccounts, dateRange, baseCurrency });
  const balanceHistory = useBalanceHistoryChart({ selectedAccounts, dateRange, baseCurrency });

  const isLoading = useMemo(() => {
    switch (activeReport) {
      case 'networth': return netWorth.loading;
      case 'income-expenses': return incomeExpenses.loading;
      case 'categories': return categoryBreakdown.loading;
      case 'balance-history': return balanceHistory.loading;
      default: return false;
    }
  }, [activeReport, netWorth.loading, incomeExpenses.loading, categoryBreakdown.loading, balanceHistory.loading]);

  const refreshData = async () => {
    switch (activeReport) {
      case 'networth': await netWorth.refresh(); break;
      case 'income-expenses': await incomeExpenses.refresh(); break;
      case 'categories': await categoryBreakdown.refresh(); break;
      case 'balance-history': await balanceHistory.refresh(); break;
    }
  };

  const reports = [
    {
      id: 'networth' as ReportType,
      title: 'Net Worth',
      description: 'Track your total net worth over time',
      icon: '📈',
    },
    {
      id: 'income-expenses' as ReportType,
      title: 'Income vs Expenses',
      description: 'Compare your income and expenses',
      icon: '📊',
    },
    {
      id: 'categories' as ReportType,
      title: 'Category Breakdown',
      description: 'See spending by category',
      icon: '🥧',
    },
    {
      id: 'balance-history' as ReportType,
      title: 'Balance History',
      description: 'Track individual account balances',
      icon: '📉',
    },
  ];

  // Memoized chart renderer with lazy loading and error boundaries
  const renderChart = useMemo(() => {
    const commonProps = {
      baseCurrency,
      height: 500,
      className: "w-full",
    };

    const ChartComponent = () => {
      switch (activeReport) {
        case 'networth':
          return <NetWorthChart data={netWorth.data} {...commonProps} />;
        case 'income-expenses':
          return <IncomeExpensesChart data={incomeExpenses.data} baseCurrency={baseCurrency} height={400} className="w-full" />;
        case 'categories':
          return <CategoryBreakdownChart data={categoryBreakdown.data} baseCurrency={baseCurrency} height={400} className="w-full" showTable={true} />;
        case 'balance-history':
          return <BalanceHistoryChart data={balanceHistory.data} baseCurrency={baseCurrency} height={400} className="w-full" />;
        default:
          return <NetWorthChart data={netWorth.data} {...commonProps} />;
      }
    };

    return (
      <ErrorBoundary
        fallback={
          <div className="bg-red-50 border border-red-200 rounded-lg p-8 text-center">
            <h3 className="text-lg font-medium text-red-900 mb-2">Chart Error</h3>
            <p className="text-red-700">Unable to load the chart. Please try refreshing the page.</p>
          </div>
        }
      >
        <Suspense
          fallback={
            <div className="flex items-center justify-center h-96">
              <ProgressIndicator
                variant="spinner"
                size="lg"
                message="Loading chart..."
                subMessage="This may take a moment for large datasets"
              />
            </div>
          }
        >
          <ChartComponent />
        </Suspense>
      </ErrorBoundary>
    );
  }, [activeReport, baseCurrency, netWorth.data, incomeExpenses.data, categoryBreakdown.data, balanceHistory.data]);

  const handleReportChange = (reportType: ReportType) => {
    if (reportType === activeReport) return;
    
    setActiveReport(reportType);
  };

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="mb-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-2">Financial Reports</h1>
        <p className="text-gray-600">
          Comprehensive analysis of your financial data with interactive visualizations
        </p>
      </div>

      {/* Report Type Selector */}
      <div className="bg-white rounded-lg shadow-sm border p-4 mb-6">
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
          {reports.map((report) => (
            <button
              key={report.id}
              onClick={() => handleReportChange(report.id)}
              disabled={isLoading}
              className={`p-4 rounded-lg border-2 transition-all duration-200 text-left disabled:opacity-50 disabled:cursor-not-allowed ${
                activeReport === report.id
                  ? 'border-blue-500 bg-blue-50 shadow-md'
                  : 'border-gray-200 hover:border-gray-300 hover:shadow-sm'
              }`}
            >
              <div className="text-2xl mb-2">{report.icon}</div>
              <h3 className={`font-semibold mb-1 ${
                activeReport === report.id ? 'text-blue-900' : 'text-gray-900'
              }`}>
                {report.title}
              </h3>
              <p className={`text-sm ${
                activeReport === report.id ? 'text-blue-700' : 'text-gray-600'
              }`}>
                {report.description}
              </p>
            </button>
          ))}
        </div>
      </div>

      {/* Controls */}
      <div className="bg-white rounded-lg shadow-sm border p-4 mb-6">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-center gap-4">
            <button
              onClick={refreshData}
              disabled={isLoading}
              className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
            >
              {isLoading ? (
                <>
                  <div className="animate-spin rounded-full h-4 w-4 border-b-2 border-white"></div>
                  Loading...
                </>
              ) : (
                <>
                  <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                    <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
                  </svg>
                  Refresh Data
                </>
              )}
            </button>

            <div className="text-sm text-gray-600">
              <span className="font-medium">{selectedAccounts.length}</span> accounts selected
            </div>

            {import.meta.env.DEV && (
              <div className="text-xs text-gray-500 bg-gray-100 px-2 py-1 rounded">
                Renders: {metrics.rerenders} |
                Time: {metrics.renderTime.toFixed(1)}ms
                {metrics.memoryUsage && ` | Memory: ${(metrics.memoryUsage / 1024 / 1024).toFixed(1)}MB`}
              </div>
            )}
          </div>

          <div className="text-sm text-gray-500">
            {dateRange.start} to {dateRange.end}
          </div>
        </div>
      </div>

      {/* Chart Display with Performance Optimizations */}
      <div className="mb-6">
        {isLoading ? (
          <div className="bg-white rounded-lg shadow-sm border p-8">
            <ProgressIndicator
              variant="bar"
              progress={Math.random() * 100} // Simulated progress
              size="lg"
              message={`Loading ${reports.find(r => r.id === activeReport)?.title} data...`}
              subMessage="Processing your financial data"
            />
          </div>
        ) : (
          renderChart
        )}
      </div>

      {/* Help Text */}
      <div className="bg-blue-50 border border-blue-200 rounded-lg p-4">
        <div className="flex items-start gap-3">
          <svg className="w-5 h-5 text-blue-500 mt-0.5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
          <div>
            <h4 className="font-medium text-blue-900 mb-1">Interactive Features</h4>
            <ul className="text-blue-800 text-sm space-y-1">
              <li>• Hover over data points to see detailed information</li>
              <li>• Click on legend items to show/hide data series</li>
              <li>• Use the account selection page to filter which accounts are included</li>
              <li>• Charts automatically update when you change date ranges or account selections</li>
            </ul>
          </div>
        </div>
      </div>
    </div>
  );
};

export default Reports;
