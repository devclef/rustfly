import React, { useMemo, useRef } from 'react';
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  BarElement,
  Title,
  Tooltip,
  Legend,
  type ChartOptions,
} from 'chart.js';
import { Bar } from 'react-chartjs-2';
import { ChartExportControls } from './ChartExportControls';

ChartJS.register(
  CategoryScale,
  LinearScale,
  BarElement,
  Title,
  Tooltip,
  Legend
);

interface IncomeExpensesData {
  income: { date: string; amount: number }[];
  expenses: { date: string; amount: number }[];
}

interface IncomeExpensesChartProps {
  data: IncomeExpensesData;
  baseCurrency: string;
  height?: number;
  className?: string;
  showExportControls?: boolean;
}

export const IncomeExpensesChart: React.FC<IncomeExpensesChartProps> = ({
  data,
  baseCurrency,
  height = 400,
  className = '',
  showExportControls = true,
}) => {
  const chartRef = useRef<ChartJS<'bar'>>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const chartData = useMemo(() => {
    // Combine and sort all dates
    const allDates = new Set([
      ...data.income.map(item => item.date),
      ...data.expenses.map(item => item.date),
    ]);
    
    const sortedDates = Array.from(allDates).sort();
    
    // Create maps for quick lookup
    const incomeMap = new Map(data.income.map(item => [item.date, item.amount]));
    const expensesMap = new Map(data.expenses.map(item => [item.date, Math.abs(item.amount)]));
    
    return {
      labels: sortedDates.map(date => {
        const dateObj = new Date(date);
        return dateObj.toLocaleDateString('en-US', {
          month: 'short',
          day: 'numeric',
        });
      }),
      datasets: [
        {
          label: `Income (${baseCurrency})`,
          data: sortedDates.map(date => incomeMap.get(date) || 0),
          backgroundColor: 'rgba(34, 197, 94, 0.8)', // green-500
          borderColor: 'rgb(34, 197, 94)',
          borderWidth: 1,
        },
        {
          label: `Expenses (${baseCurrency})`,
          data: sortedDates.map(date => expensesMap.get(date) || 0),
          backgroundColor: 'rgba(239, 68, 68, 0.8)', // red-500
          borderColor: 'rgb(239, 68, 68)',
          borderWidth: 1,
        },
      ],
    };
  }, [data, baseCurrency]);

  const options: ChartOptions<'bar'> = useMemo(() => ({
    responsive: true,
    maintainAspectRatio: false,
    interaction: {
      mode: 'index' as const,
      intersect: false,
    },
    plugins: {
      legend: {
        position: 'top' as const,
        labels: {
          usePointStyle: true,
          padding: 20,
        },
      },
      title: {
        display: true,
        text: 'Income vs Expenses Comparison',
        font: {
          size: 16,
          weight: 'bold',
        },
        padding: {
          top: 10,
          bottom: 30,
        },
      },
      tooltip: {
        backgroundColor: 'rgba(0, 0, 0, 0.8)',
        titleColor: 'white',
        bodyColor: 'white',
        borderColor: 'rgba(59, 130, 246, 0.5)',
        borderWidth: 1,
        cornerRadius: 8,
        callbacks: {
          label: (context) => {
            const value = context.parsed.y;
            if (value === null || value === undefined) return `${context.dataset.label}: No data`;
            const formattedValue = new Intl.NumberFormat('en-US', {
              style: 'currency',
              currency: baseCurrency,
              minimumFractionDigits: 2,
              maximumFractionDigits: 2,
            }).format(value);
            return `${context.dataset.label}: ${formattedValue}`;
          },
          afterBody: (tooltipItems) => {
            if (tooltipItems.length === 2) {
              const income = tooltipItems.find(item => item.datasetIndex === 0)?.parsed.y || 0;
              const expenses = tooltipItems.find(item => item.datasetIndex === 1)?.parsed.y || 0;
              const netIncome = income - expenses;
              const formattedNet = new Intl.NumberFormat('en-US', {
                style: 'currency',
                currency: baseCurrency,
                minimumFractionDigits: 2,
                maximumFractionDigits: 2,
              }).format(netIncome);
              return [`Net Income: ${formattedNet}`];
            }
            return [];
          },
        },
      },
    },
    scales: {
      x: {
        display: true,
        title: {
          display: true,
          text: 'Date',
          font: {
            weight: 'bold',
          },
        },
        grid: {
          color: 'rgba(0, 0, 0, 0.1)',
        },
      },
      y: {
        display: true,
        title: {
          display: true,
          text: `Amount (${baseCurrency})`,
          font: {
            weight: 'bold',
          },
        },
        grid: {
          color: 'rgba(0, 0, 0, 0.1)',
        },
        ticks: {
          callback: function(value) {
            return new Intl.NumberFormat('en-US', {
              style: 'currency',
              currency: baseCurrency,
              notation: 'compact',
              maximumFractionDigits: 1,
            }).format(value as number);
          },
        },
      },
    },
  }), [baseCurrency]);

  if (!data.income.length && !data.expenses.length) {
    return (
      <div className={`flex items-center justify-center bg-gray-50 rounded-lg ${className}`} style={{ height }}>
        <div className="text-center">
          <div className="text-gray-400 text-lg mb-2">📊</div>
          <p className="text-gray-600">No income or expense data available</p>
          <p className="text-gray-500 text-sm">Select accounts and a date range to view your income vs expenses</p>
        </div>
      </div>
    );
  }

  return (
    <div ref={containerRef} className={`bg-white rounded-lg shadow-sm border p-4 ${className}`}>
      <div style={{ height }}>
        <Bar ref={chartRef} data={chartData} options={options} />
      </div>
      
      {/* Chart summary */}
      <div className="mt-4 pt-4 border-t border-gray-200">
        <div className="grid grid-cols-3 gap-4 text-sm mb-4">
          <div className="text-center">
            <div className="font-medium text-green-600">
              {new Intl.NumberFormat('en-US', {
                style: 'currency',
                currency: baseCurrency,
                notation: 'compact',
              }).format(data.income.reduce((sum, item) => sum + item.amount, 0))}
            </div>
            <div className="text-gray-600">Total Income</div>
          </div>
          <div className="text-center">
            <div className="font-medium text-red-600">
              {new Intl.NumberFormat('en-US', {
                style: 'currency',
                currency: baseCurrency,
                notation: 'compact',
              }).format(data.expenses.reduce((sum, item) => sum + Math.abs(item.amount), 0))}
            </div>
            <div className="text-gray-600">Total Expenses</div>
          </div>
          <div className="text-center">
            <div className={`font-medium ${
              (data.income.reduce((sum, item) => sum + item.amount, 0) - 
               data.expenses.reduce((sum, item) => sum + Math.abs(item.amount), 0)) >= 0 
                ? 'text-green-600' : 'text-red-600'
            }`}>
              {new Intl.NumberFormat('en-US', {
                style: 'currency',
                currency: baseCurrency,
                notation: 'compact',
              }).format(
                data.income.reduce((sum, item) => sum + item.amount, 0) - 
                data.expenses.reduce((sum, item) => sum + Math.abs(item.amount), 0)
              )}
            </div>
            <div className="text-gray-600">Net Income</div>
          </div>
        </div>
        
        {showExportControls && (
          <div className="flex justify-end">
            <ChartExportControls
              chartRef={chartRef}
              containerRef={containerRef}
              data={data}
              chartType="income-expenses"
              filename="income-expenses-chart"
            />
          </div>
        )}
      </div>
    </div>
  );
};

export default IncomeExpensesChart;