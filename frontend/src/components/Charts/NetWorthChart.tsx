import React, { useMemo, useRef } from 'react';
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
  type TooltipItem,
  type InteractionItem,
  type ChartEvent,
} from 'chart.js';
import { Line, getElementAtEvent } from 'react-chartjs-2';
import { NetWorthPoint } from '../../types';
import { ChartExportControls } from './ChartExportControls';

// Register Chart.js components
ChartJS.register(
  CategoryScale,
  LinearScale,
  PointElement,
  LineElement,
  Title,
  Tooltip,
  Legend
);

interface NetWorthChartProps {
  data: NetWorthPoint[];
  baseCurrency: string;
  onDataPointClick?: (point: NetWorthPoint) => void;
  height?: number;
  className?: string;
  showExportControls?: boolean;
}

export const NetWorthChart: React.FC<NetWorthChartProps> = ({
  data,
  baseCurrency,
  onDataPointClick,
  height = 400,
  className = '',
  showExportControls = true,
}) => {
  const chartRef = useRef<ChartJS<'line'>>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  // Prepare chart data
  const chartData = useMemo(() => {
    const sortedData = [...data].sort((a, b) => new Date(a.date).getTime() - new Date(b.date).getTime());
    
    return {
      labels: sortedData.map(point => {
        const date = new Date(point.date);
        return date.toLocaleDateString('en-US', {
          month: 'short',
          day: 'numeric',
          year: 'numeric'
        });
      }),
      datasets: [
        {
          label: `Net Worth (${baseCurrency})`,
          data: sortedData.map(point => point.value),
          borderColor: 'rgb(59, 130, 246)', // blue-500
          backgroundColor: 'rgba(59, 130, 246, 0.1)',
          borderWidth: 2,
          fill: true,
          tension: 0.1,
          pointRadius: 4,
          pointHoverRadius: 6,
          pointBackgroundColor: 'rgb(59, 130, 246)',
          pointBorderColor: 'white',
          pointBorderWidth: 2,
        },
      ],
    };
  }, [data, baseCurrency]);

  // Chart options with interactive features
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
          padding: 20,
        },
      },
      title: {
        display: true,
        text: 'Net Worth Over Time',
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
        displayColors: false,
        callbacks: {
          title: (tooltipItems: TooltipItem<'line'>[]) => {
            const index = tooltipItems[0]?.dataIndex;
            if (index === undefined) return '';
            const point = data[index];
            if (!point) return '';
            const date = new Date(point.date);
            return date.toLocaleDateString('en-US', {
              weekday: 'long',
              year: 'numeric',
              month: 'long',
              day: 'numeric',
            });
          },
          label: (context: TooltipItem<'line'>) => {
            const value = context.parsed.y;
            if (value === null || value === undefined) return 'Net Worth: No data';
            const formattedValue = new Intl.NumberFormat('en-US', {
              style: 'currency',
              currency: baseCurrency,
              minimumFractionDigits: 2,
              maximumFractionDigits: 2,
            }).format(value);
            return `Net Worth: ${formattedValue}`;
          },
          afterBody: (tooltipItems: TooltipItem<'line'>[]) => {
            const index = tooltipItems[0]?.dataIndex;
            if (index === undefined) return [];
            const point = data[index];
            if (!point) return [];
            
            // Show account breakdown if available
            if (point.account_breakdown && Object.keys(point.account_breakdown).length > 0) {
              const breakdown = Object.entries(point.account_breakdown)
                .map(([accountId, balance]) => {
                  const formattedBalance = new Intl.NumberFormat('en-US', {
                    style: 'currency',
                    currency: baseCurrency,
                    minimumFractionDigits: 2,
                    maximumFractionDigits: 2,
                  }).format(balance);
                  return `Account ${accountId}: ${formattedBalance}`;
                })
                .slice(0, 5); // Limit to top 5 accounts
              
              return ['', 'Account Breakdown:', ...breakdown];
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
          text: `Net Worth (${baseCurrency})`,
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
    // Enable zoom and pan
    onHover: (_event: ChartEvent, activeElements: InteractionItem[]) => {
      if (chartRef.current) {
        chartRef.current.canvas.style.cursor = activeElements.length > 0 ? 'pointer' : 'default';
      }
    },
  }), [data, baseCurrency]);

  // Handle chart click events
  const handleChartClick = (event: React.MouseEvent<HTMLCanvasElement>) => {
    if (!chartRef.current || !onDataPointClick) return;

    const elements = getElementAtEvent(chartRef.current, event);
    if (elements.length > 0) {
      const elementIndex = elements[0]?.index;
      if (elementIndex !== undefined) {
        const clickedPoint = data[elementIndex];
        if (clickedPoint) {
          onDataPointClick(clickedPoint);
        }
      }
    }
  };

  if (!data || data.length === 0) {
    return (
      <div className={`flex items-center justify-center bg-gray-50 rounded-lg ${className}`} style={{ height }}>
        <div className="text-center">
          <div className="text-gray-400 text-lg mb-2">📈</div>
          <p className="text-gray-600">No net worth data available</p>
          <p className="text-gray-500 text-sm">Select accounts and a date range to view your net worth trend</p>
        </div>
      </div>
    );
  }

  return (
    <div ref={containerRef} className={`bg-white rounded-lg shadow-sm border p-4 ${className}`}>
      <div style={{ height }}>
        <Line
          ref={chartRef}
          data={chartData}
          options={options}
          onClick={handleChartClick}
        />
      </div>
      
      {/* Chart summary and export controls */}
      <div className="mt-4 pt-4 border-t border-gray-200">
        <div className="flex flex-wrap justify-between items-center gap-4 text-sm text-gray-600">
          <div className="flex items-center gap-4">
            <span>Data points: {data.length}</span>
            <span>
              Period: {data.length > 0 ? (
                <>
                  {new Date(data[0]!.date).toLocaleDateString()} - {new Date(data[data.length - 1]!.date).toLocaleDateString()}
                </>
              ) : 'No data'}
            </span>
          </div>
          
          {showExportControls && (
            <ChartExportControls
              chartRef={chartRef}
              containerRef={containerRef}
              data={data}
              chartType="networth"
              filename="net-worth-chart"
            />
          )}
        </div>
      </div>
    </div>
  );
};

export default NetWorthChart;