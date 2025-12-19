import React from 'react';
import LoadingSpinner from '@/components/Layout/LoadingSpinner';

interface StatCardProps {
  title: string;
  value: string | number;
  icon: string;
  iconColor: string;
  isLoading?: boolean;
  trend?: {
    value: number;
    isPositive: boolean;
  };
}

const StatCard: React.FC<StatCardProps> = ({
  title,
  value,
  icon,
  iconColor,
  isLoading = false,
  trend,
}) => {
  return (
    <div className="bg-white rounded-lg shadow p-6">
      <div className="flex items-center">
        <div className="flex-shrink-0">
          <div className={`w-8 h-8 ${iconColor} rounded-full flex items-center justify-center`}>
            <span className="text-sm">{icon}</span>
          </div>
        </div>
        <div className="ml-4 flex-1">
          <p className="text-sm font-medium text-gray-500">{title}</p>
          <div className="flex items-center space-x-2">
            {isLoading ? (
              <div className="flex items-center">
                <LoadingSpinner size="sm" className="mr-2" />
                <span className="text-sm text-gray-400">Loading...</span>
              </div>
            ) : (
              <>
                <p className="text-2xl font-semibold text-gray-900">{value}</p>
                {trend && (
                  <span
                    className={`text-sm font-medium ${
                      trend.isPositive ? 'text-green-600' : 'text-red-600'
                    }`}
                  >
                    {trend.isPositive ? '↗' : '↘'} {Math.abs(trend.value)}%
                  </span>
                )}
              </>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};

interface DashboardStatsProps {
  stats: {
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
  };
}

const DashboardStats: React.FC<DashboardStatsProps> = ({ stats }) => {
  const formatCurrency = (value: number, currency: string) => {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: currency,
      minimumFractionDigits: 0,
      maximumFractionDigits: 0,
    }).format(value);
  };

  return (
    <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
      <StatCard
        title="Net Worth"
        value={stats.netWorth.isLoading ? '' : formatCurrency(stats.netWorth.value, stats.netWorth.currency)}
        icon="💰"
        iconColor="bg-green-100 text-green-600"
        isLoading={stats.netWorth.isLoading}
        {...(stats.netWorth.trend && { trend: stats.netWorth.trend })}
      />
      
      <StatCard
        title="Monthly Income"
        value={stats.monthlyIncome.isLoading ? '' : formatCurrency(stats.monthlyIncome.value, stats.monthlyIncome.currency)}
        icon="📈"
        iconColor="bg-blue-100 text-blue-600"
        isLoading={stats.monthlyIncome.isLoading}
        {...(stats.monthlyIncome.trend && { trend: stats.monthlyIncome.trend })}
      />
      
      <StatCard
        title="Monthly Expenses"
        value={stats.monthlyExpenses.isLoading ? '' : formatCurrency(stats.monthlyExpenses.value, stats.monthlyExpenses.currency)}
        icon="📉"
        iconColor="bg-red-100 text-red-600"
        isLoading={stats.monthlyExpenses.isLoading}
        {...(stats.monthlyExpenses.trend && { trend: stats.monthlyExpenses.trend })}
      />
      
      <StatCard
        title="Active Accounts"
        value={stats.activeAccounts.isLoading ? '' : stats.activeAccounts.value}
        icon="🏦"
        iconColor="bg-purple-100 text-purple-600"
        isLoading={stats.activeAccounts.isLoading}
      />
    </div>
  );
};

export default DashboardStats;