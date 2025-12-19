import React, { useState } from 'react';
import { Chart } from 'chart.js';
import {
  exportChartAsPNG,
  exportChartAsSVG,
  exportChartAsPDF,
  exportChartDataAsCSV,
  exportChartContainerAsPDF,
  printChart,
  type ExportOptions,
} from '../../utils/chartExport';

interface ChartExportControlsProps {
  chartRef: React.RefObject<Chart>;
  containerRef?: React.RefObject<HTMLDivElement>;
  data: any;
  chartType: 'networth' | 'income-expenses' | 'categories' | 'balance-history';
  filename?: string;
  className?: string;
}

export const ChartExportControls: React.FC<ChartExportControlsProps> = ({
  chartRef,
  containerRef,
  data,
  chartType,
  filename = 'chart',
  className = '',
}) => {
  const [isExporting, setIsExporting] = useState(false);
  const [exportError, setExportError] = useState<string | null>(null);

  const handleExport = async (format: 'png' | 'svg' | 'pdf' | 'csv' | 'print') => {
    setIsExporting(true);
    setExportError(null);

    try {
      const options: ExportOptions = {
        filename: `${filename}-${new Date().toISOString().split('T')[0]}`,
      };

      switch (format) {
        case 'png':
          await exportChartAsPNG(chartRef, options);
          break;
        case 'svg':
          await exportChartAsSVG(chartRef, options);
          break;
        case 'pdf':
          if (containerRef) {
            await exportChartContainerAsPDF(containerRef, options);
          } else {
            await exportChartAsPDF(chartRef, options);
          }
          break;
        case 'csv':
          exportChartDataAsCSV(data, chartType, options);
          break;
        case 'print':
          printChart(chartRef);
          break;
        default:
          throw new Error(`Unsupported export format: ${format}`);
      }
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : 'Export failed';
      setExportError(errorMessage);
      console.error('Export error:', error);
    } finally {
      setIsExporting(false);
    }
  };

  return (
    <div className={`flex flex-wrap items-center gap-2 ${className}`}>
      <span className="text-sm text-gray-600 mr-2">Export:</span>
      
      <button
        onClick={() => handleExport('png')}
        disabled={isExporting}
        className="px-3 py-1 text-xs bg-blue-100 text-blue-700 rounded hover:bg-blue-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-1"
        title="Export as PNG image"
      >
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
        </svg>
        PNG
      </button>

      <button
        onClick={() => handleExport('svg')}
        disabled={isExporting}
        className="px-3 py-1 text-xs bg-green-100 text-green-700 rounded hover:bg-green-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-1"
        title="Export as SVG vector image"
      >
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M7 21a4 4 0 01-4-4V5a2 2 0 012-2h4a2 2 0 012 2v12a4 4 0 01-4 4zM21 5a2 2 0 00-2-2h-4a2 2 0 00-2 2v12a4 4 0 004 4h4a2 2 0 002-2V5z" />
        </svg>
        SVG
      </button>

      <button
        onClick={() => handleExport('pdf')}
        disabled={isExporting}
        className="px-3 py-1 text-xs bg-red-100 text-red-700 rounded hover:bg-red-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-1"
        title="Export as PDF document"
      >
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 10v6m0 0l-3-3m3 3l3-3m2 8H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
        </svg>
        PDF
      </button>

      <button
        onClick={() => handleExport('csv')}
        disabled={isExporting}
        className="px-3 py-1 text-xs bg-yellow-100 text-yellow-700 rounded hover:bg-yellow-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-1"
        title="Export data as CSV file"
      >
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
        </svg>
        CSV
      </button>

      <button
        onClick={() => handleExport('print')}
        disabled={isExporting}
        className="px-3 py-1 text-xs bg-gray-100 text-gray-700 rounded hover:bg-gray-200 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-1"
        title="Print chart"
      >
        <svg className="w-3 h-3" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 17h2a2 2 0 002-2v-4a2 2 0 00-2-2H5a2 2 0 00-2 2v4a2 2 0 002 2h2m2 4h6a2 2 0 002-2v-4a2 2 0 00-2-2H9a2 2 0 00-2 2v4a2 2 0 002 2zm8-12V5a2 2 0 00-2-2H9a2 2 0 00-2 2v4h10z" />
        </svg>
        Print
      </button>

      {isExporting && (
        <div className="flex items-center gap-2 text-sm text-blue-600">
          <div className="animate-spin rounded-full h-3 w-3 border-b-2 border-blue-600"></div>
          Exporting...
        </div>
      )}

      {exportError && (
        <div className="text-xs text-red-600 bg-red-50 px-2 py-1 rounded">
          {exportError}
        </div>
      )}
    </div>
  );
};

export default ChartExportControls;