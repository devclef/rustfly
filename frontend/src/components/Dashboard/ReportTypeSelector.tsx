import React from 'react';
import { ReportType } from '@/types';
import ReportCard from './ReportCard';

interface ReportTypeSelectorProps {
  selectedType: ReportType;
  onTypeChange: (type: ReportType) => void;
  isLoading?: boolean;
}

const ReportTypeSelector: React.FC<ReportTypeSelectorProps> = ({
  selectedType,
  onTypeChange,
  isLoading = false,
}) => {
  const reportTypes = [
    {
      type: ReportType.NetWorth,
      title: 'Net Worth',
      icon: '💰',
      description: 'Track your total assets minus liabilities over time',
    },
    {
      type: ReportType.IncomeExpenses,
      title: 'Income vs Expenses',
      icon: '📊',
      description: 'Compare your income and expenses trends',
    },
    {
      type: ReportType.CategoryBreakdown,
      title: 'Category Breakdown',
      icon: '🥧',
      description: 'See spending breakdown by category',
    },
    {
      type: ReportType.BalanceHistory,
      title: 'Balance History',
      icon: '📈',
      description: 'View account balance progression over time',
    },
  ];

  return (
    <div className="space-y-4">
      <h2 className="text-lg font-semibold text-gray-900">Select Report Type</h2>
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {reportTypes.map((report) => (
          <ReportCard
            key={report.type}
            title={report.title}
            reportType={report.type}
            icon={report.icon}
            description={report.description}
            isActive={selectedType === report.type}
            isLoading={isLoading && selectedType === report.type}
            onClick={() => onTypeChange(report.type)}
          />
        ))}
      </div>
    </div>
  );
};

export default ReportTypeSelector;