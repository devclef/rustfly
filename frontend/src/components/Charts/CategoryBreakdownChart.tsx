import React, { useMemo, useRef } from 'react';
import {
  Chart as ChartJS,
  ArcElement,
  Tooltip,
  Legend,
  type ChartOptions,
} from 'chart.js';
import { Pie } from 'react-chartjs-2';
import { ChartExportControls } from './ChartExportControls';

ChartJS.register(ArcElement, Tooltip, Legend);

interface CategoryData {
  name: string;
  amount: number;
  percentage: number;
}

interface CategoryBreakdownChartProps {
  data: CategoryData[];
  baseCurrency: string;
  height?: number;
  className?: string;
  showTable?: boolean;
  showExportControls?: boolean;
}

// Generate distinct colors for categories
const generateColors = (count: number): string[] => {
  const colors = [
    'rgba(59, 130, 246, 0.8)',   // blue
    'rgba(239, 68, 68, 0.8)',    // red
    'rgba(34, 197, 94, 0.8)',    // green
    'rgba(245, 158, 11, 0.8)',   // amber
    'rgba(168, 85, 247, 0.8)',   // purple
    'rgba(236, 72, 153, 0.8)',   // pink
    'rgba(14, 165, 233, 0.8)',   // sky
    'rgba(34, 197, 94, 0.8)',    // emerald
    'rgba(251, 146, 60, 0.8)',   // orange
    'rgba(139, 92, 246, 0.8)',   // violet
  ];
  
  const result: string[] = [];
  for (let i = 0; i < count; i++) {
    if (i < colors.length) {
      result.push(colors[i]!); // Non-null assertion since we know it exists
    } else {
      // Generate additional colors using HSL
      const hue = (i * 137.508) % 360; // Golden angle approximation
      result.push(`hsla(${hue}, 70%, 60%, 0.8)`);
    }
  }
  return result;
};

export const CategoryBreakdownChart: React.FC<CategoryBreakdownChartProps> = ({
  data,
  baseCurrency,
  height = 400,
  className = '',
  showTable = true,
  showExportControls = true,
}) => {
  const chartRef = useRef<ChartJS<'pie'>>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const chartData = useMemo(() => {
    const sortedData = [...data].sort((a, b) => Math.abs(b.amount) - Math.abs(a.amount));
    const colors = generateColors(sortedData.length);
    
    return {
      labels: sortedData.map(item => item.name),
      datasets: [
        {
          label: `Amount (${baseCurrency})`,
          data: sortedData.map(item => Math.abs(item.amount)),
          backgroundColor: colors,
          borderColor: colors.map(color => color.replace('0.8', '1')),
          borderWidth: 2,
          hoverOffset: 4,
        },
      ],
    };
  }, [data, baseCurrency]);

  const options: ChartOptions<'pie'> = useMemo(() => ({
    responsive: true,
    maintainAspectRatio: false,
    plugins: {
      legend: {
        position: 'right' as const,
        labels: {
          usePointStyle: true,
          padding: 15,
          generateLabels: (chart) => {
            const data = chart.data;
            if (data.labels && data.datasets.length) {
              return data.labels.map((label, i) => {
                const dataset = data.datasets[0];
                if (!dataset) return null;
                
                const value = dataset.data[i] as number;
                const total = (dataset.data as number[]).reduce((sum, val) => sum + val, 0);
                const percentage = ((value / total) * 100).toFixed(1);
                
                const backgroundColor = Array.isArray(dataset.backgroundColor) 
                  ? dataset.backgroundColor[i] as string
                  : dataset.backgroundColor as string;
                const borderColor = Array.isArray(dataset.borderColor)
                  ? dataset.borderColor[i] as string  
                  : dataset.borderColor as string;
                
                return {
                  text: `${label} (${percentage}%)`,
                  fillStyle: backgroundColor || 'rgba(59, 130, 246, 0.8)',
                  strokeStyle: borderColor || 'rgb(59, 130, 246)',
                  lineWidth: dataset.borderWidth as number || 2,
                  hidden: false,
                  index: i,
                };
              }).filter((item): item is NonNullable<typeof item> => item !== null);
            }
            return [];
          },
        },
      },
      title: {
        display: true,
        text: 'Category Breakdown',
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
            const value = context.parsed;
            const total = (context.dataset.data as number[]).reduce((sum, val) => sum + val, 0);
            const percentage = ((value / total) * 100).toFixed(1);
            const formattedValue = new Intl.NumberFormat('en-US', {
              style: 'currency',
              currency: baseCurrency,
              minimumFractionDigits: 2,
              maximumFractionDigits: 2,
            }).format(value);
            return `${context.label}: ${formattedValue} (${percentage}%)`;
          },
        },
      },
    },
  }), [baseCurrency]);

  if (!data || data.length === 0) {
    return (
      <div className={`flex items-center justify-center bg-gray-50 rounded-lg ${className}`} style={{ height }}>
        <div className="text-center">
          <div className="text-gray-400 text-lg mb-2">🥧</div>
          <p className="text-gray-600">No category data available</p>
          <p className="text-gray-500 text-sm">Select accounts and a date range to view category breakdown</p>
        </div>
      </div>
    );
  }

  const totalAmount = data.reduce((sum, item) => sum + Math.abs(item.amount), 0);

  return (
    <div ref={containerRef} className={`bg-white rounded-lg shadow-sm border p-4 ${className}`}>
      <div style={{ height }}>
        <Pie ref={chartRef} data={chartData} options={options} />
      </div>
      
      {showTable && (
        <div className="mt-6 pt-4 border-t border-gray-200">
          <h4 className="font-medium text-gray-900 mb-3">Category Details</h4>
          <div className="overflow-x-auto">
            <table className="min-w-full divide-y divide-gray-200">
              <thead className="bg-gray-50">
                <tr>
                  <th className="px-3 py-2 text-left text-xs font-medium text-gray-500 uppercase tracking-wider">
                    Category
                  </th>
                  <th className="px-3 py-2 text-right text-xs font-medium text-gray-500 uppercase tracking-wider">
                    Amount
                  </th>
                  <th className="px-3 py-2 text-right text-xs font-medium text-gray-500 uppercase tracking-wider">
                    Percentage
                  </th>
                </tr>
              </thead>
              <tbody className="bg-white divide-y divide-gray-200">
                {[...data]
                  .sort((a, b) => Math.abs(b.amount) - Math.abs(a.amount))
                  .map((category, index) => (
                    <tr key={category.name} className={index % 2 === 0 ? 'bg-white' : 'bg-gray-50'}>
                      <td className="px-3 py-2 whitespace-nowrap text-sm text-gray-900">
                        <div className="flex items-center">
                          <div 
                            className="w-3 h-3 rounded-full mr-2"
                            style={{ backgroundColor: generateColors(data.length)[index] }}
                          ></div>
                          {category.name}
                        </div>
                      </td>
                      <td className="px-3 py-2 whitespace-nowrap text-sm text-gray-900 text-right">
                        {new Intl.NumberFormat('en-US', {
                          style: 'currency',
                          currency: baseCurrency,
                          minimumFractionDigits: 2,
                          maximumFractionDigits: 2,
                        }).format(Math.abs(category.amount))}
                      </td>
                      <td className="px-3 py-2 whitespace-nowrap text-sm text-gray-900 text-right">
                        {category.percentage.toFixed(1)}%
                      </td>
                    </tr>
                  ))}
              </tbody>
              <tfoot className="bg-gray-100">
                <tr>
                  <td className="px-3 py-2 whitespace-nowrap text-sm font-medium text-gray-900">
                    Total
                  </td>
                  <td className="px-3 py-2 whitespace-nowrap text-sm font-medium text-gray-900 text-right">
                    {new Intl.NumberFormat('en-US', {
                      style: 'currency',
                      currency: baseCurrency,
                      minimumFractionDigits: 2,
                      maximumFractionDigits: 2,
                    }).format(totalAmount)}
                  </td>
                  <td className="px-3 py-2 whitespace-nowrap text-sm font-medium text-gray-900 text-right">
                    100.0%
                  </td>
                </tr>
              </tfoot>
            </table>
          </div>
          
          {showExportControls && (
            <div className="mt-4 pt-4 border-t border-gray-200 flex justify-end">
              <ChartExportControls
                chartRef={chartRef}
                containerRef={containerRef}
                data={data}
                chartType="categories"
                filename="category-breakdown-chart"
              />
            </div>
          )}
        </div>
      )}
      
      {!showTable && showExportControls && (
        <div className="mt-4 pt-4 border-t border-gray-200 flex justify-end">
          <ChartExportControls
            chartRef={chartRef}
            containerRef={containerRef}
            data={data}
            chartType="categories"
            filename="category-breakdown-chart"
          />
        </div>
      )}
    </div>
  );
};

export default CategoryBreakdownChart;