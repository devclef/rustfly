import React, { useMemo, useState, useRef } from 'react';
import {
  Chart as ChartJS,
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend,
  type ChartOptions,
} from 'chart.js';
import { Line } from 'react-chartjs-2';
import { ChartExportControls } from './ChartExportControls';

ChartJS.register(
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend
);

interface BalanceHistoryPoint {
  date: string;
  balance: number;
}

interface AccountBalanceHistory {
  id: number;
  name: string;
  history: BalanceHistoryPoint[];
}

interface BalanceHistoryChartProps {
  data: AccountBalanceHistory[];
  baseCurrency: string;
  height?: number;
  className?: string;
  showExportControls?: boolean;
}

// Generate distinct colors for accounts
const generateAccountColors = (count: number): Array<{ border: string; background: string }> => {
  const colorPairs = [
    { border: 'rgb(59, 130, 246)', background: 'rgba(59, 130, 246, 0.1)' },   // blue
    { border: 'rgb(239, 68, 68)', background: 'rgba(239, 68, 68, 0.1)' },     // red
    { border: 'rgb(34, 197, 94)', background: 'rgba(34, 197, 94, 0.1)' },     // green
    { border: 'rgb(245, 158, 11)', background: 'rgba(245, 158, 11, 0.1)' },   // amber
    { border: 'rgb(168, 85, 247)', background: 'rgba(168, 85, 247, 0.1)' },   // purple
    { border: 'rgb(236, 72, 153)', background: 'rgba(236, 72, 153, 0.1)' },   // pink
    { border: 'rgb(14, 165, 233)', background: 'rgba(14, 165, 233, 0.1)' },   // sky
    { border: 'rgb(251, 146, 60)', background: 'rgba(251, 146, 60, 0.1)' },   // orange
    { border: 'rgb(139, 92, 246)', background: 'rgba(139, 92, 246, 0.1)' },   // violet
    { border: 'rgb(20, 184, 166)', background: 'rgba(20, 184, 166, 0.1)' },   // teal
  ];
  
  const result: Array<{ border: string; background: string }> = [];
  for (let i = 0; i < count; i++) {
    if (i < colorPairs.length) {
      result.push(colorPairs[i]!); // Non-null assertion since we know it exists
    } else {
      const hue = (i * 137.508) % 360;
      result.push({
        border: `hsl(${hue}, 70%, 50%)`,
        background: `hsla(${hue}, 70%, 50%, 0.1)`,
      });
    }
  }
  return result;
};

export const BalanceHistoryChart: React.FC<BalanceHistoryChartProps> = ({
  data,
  baseCurrency,
  height = 400,
  className = '',
  showExportControls = true,
}) => {
  const chartRef = useRef<ChartJS<'line'>>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [visibleAccounts, setVisibleAccounts] = useState<Set<number>>(
    new Set(data.map(account => account.id))
  );

  const chartData = useMemo(() => {
    // Get all unique dates across all accounts
    const allDates = new Set<string>();
    data.forEach(account => {
      account.history.forEach(point => allDates.add(point.date));
    });
    
    const sortedDates = Array.from(allDates).sort();
    const colors = generateAccountColors(data.length);
    
    return {
      labels: sortedDates.map(date => {
        const dateObj = new Date(date);
        return dateObj.toLocaleDateString('en-US', {
          month: 'short',
          day: 'numeric',
          year: 'numeric',
        });
      }),
      datasets: data.map((account, index) => {
        const historyMap = new Map(
          account.history.map(point => [point.date, point.balance])
        );
        
        return {
          label: account.name,
          data: sortedDates.map(date => historyMap.get(date) ?? null),
          borderColor: colors[index]?.border || 'rgb(59, 130, 246)',
          backgroundColor: colors[index]?.background || 'rgba(59, 130, 246, 0.1)',
          borderWidth: 2,
          fill: false,
          tension: 0.1,
          pointRadius: 3,
          pointHoverRadius: 5,
          spanGaps: true, // Connect points even if there are null values
          hidden: !visibleAccounts.has(account.id),
        };
      }),
    };
  }, [data, visibleAccounts]);

  const options: ChartOptions<'line'> = useMemo(() => ({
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
          padding: 15,
          generateLabels: (chart) => {
            const original = ChartJS.defaults.plugins.legend.labels.generateLabels;
            const labels = original.call(ChartJS.defaults.plugins.legend.labels, chart);
            
            return labels.map((label, index) => ({
              ...label,
              text: `${label.text} (${visibleAccounts.has(data[index]?.id || 0) ? 'visible' : 'hidden'})`,
            }));
          },
        },
        onClick: (_e, legendItem, _legend) => {
          const index = legendItem.datasetIndex;
          if (index !== undefined && data[index]) {
            const accountId = data[index].id;
            setVisibleAccounts(prev => {
              const newSet = new Set(prev);
              if (newSet.has(accountId)) {
                newSet.delete(accountId);
              } else {
                newSet.add(accountId);
              }
              return newSet;
            });
          }
        },
      },
      title: {
        display: true,
        text: 'Account Balance History',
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
          title: (tooltipItems) => {
            return tooltipItems[0]?.label || '';
          },
          label: (context) => {
            const value = context.parsed.y;
            if (value === null) return `${context.dataset.label}: No data`;
            
            const formattedValue = new Intl.NumberFormat('en-US', {
              style: 'currency',
              currency: baseCurrency,
              minimumFractionDigits: 2,
              maximumFractionDigits: 2,
            }).format(value);
            return `${context.dataset.label}: ${formattedValue}`;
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
          text: `Balance (${baseCurrency})`,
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
  }), [baseCurrency, data, visibleAccounts]);

  if (!data || data.length === 0) {
    return (
      <div className={`flex items-center justify-center bg-gray-50 rounded-lg ${className}`} style={{ height }}>
        <div className="text-center">
          <div className="text-gray-400 text-lg mb-2">📈</div>
          <p className="text-gray-600">No balance history data available</p>
          <p className="text-gray-500 text-sm">Select accounts and a date range to view balance history</p>
        </div>
      </div>
    );
  }

  return (
    <div ref={containerRef} className={`bg-white rounded-lg shadow-sm border p-4 ${className}`}>
      <div style={{ height }}>
        <Line ref={chartRef} data={chartData} options={options} />
      </div>
      
      {/* Account filters */}
      <div className="mt-4 pt-4 border-t border-gray-200">
        <div className="flex flex-wrap gap-2">
          <button
            onClick={() => setVisibleAccounts(new Set(data.map(a => a.id)))}
            className="px-3 py-1 text-xs bg-blue-100 text-blue-700 rounded hover:bg-blue-200"
          >
            Show All
          </button>
          <button
            onClick={() => setVisibleAccounts(new Set())}
            className="px-3 py-1 text-xs bg-gray-100 text-gray-700 rounded hover:bg-gray-200"
          >
            Hide All
          </button>
          <div className="flex-1"></div>
          <span className="text-xs text-gray-500 self-center">
            {visibleAccounts.size} of {data.length} accounts visible
          </span>
        </div>
      </div>

      {/* Summary statistics */}
      <div className="mt-4 pt-4 border-t border-gray-200">
        <div className="grid grid-cols-1 md:grid-cols-3 gap-4 text-sm">
          {data
            .filter(account => visibleAccounts.has(account.id))
            .slice(0, 3)
            .map(account => {
              const latestBalance = account.history[account.history.length - 1]?.balance || 0;
              const earliestBalance = account.history[0]?.balance || 0;
              const change = latestBalance - earliestBalance;
              const changePercent = earliestBalance !== 0 
                ? ((change / earliestBalance) * 100).toFixed(1)
                : '0.0';
              
              return (
                <div key={account.id} className="text-center">
                  <div className="font-medium text-gray-900">{account.name}</div>
                  <div className="text-lg font-bold text-blue-600">
                    {new Intl.NumberFormat('en-US', {
                      style: 'currency',
                      currency: baseCurrency,
                      notation: 'compact',
                    }).format(latestBalance)}
                  </div>
                  <div className={`text-xs ${change >= 0 ? 'text-green-600' : 'text-red-600'}`}>
                    {change >= 0 ? '↑' : '↓'} {changePercent}%
                  </div>
                </div>
              );
            })}
        </div>
        
        {showExportControls && (
          <div className="mt-4 pt-4 border-t border-gray-200 flex justify-end">
            <ChartExportControls
              chartRef={chartRef}
              containerRef={containerRef}
              data={data}
              chartType="balance-history"
              filename="balance-history-chart"
            />
          </div>
        )}
      </div>
    </div>
  );
};

export default BalanceHistoryChart;