import React, { useState } from 'react';
import { NetWorthChart } from '../components/Charts';
import { useNetWorthChart, useChartInteractions } from '../hooks';
import { useAppState } from '../hooks/useAppState';
import { NetWorthPoint } from '../types';

const NetWorthPage: React.FC = () => {
  const { selectedAccounts, dateRange, baseCurrency } = useAppState();
  const [autoRefresh, setAutoRefresh] = useState(false);
  
  const {
    data,
    loading,
    error,
    refresh,
    lastUpdated,
  } = useNetWorthChart({
    selectedAccounts,
    dateRange,
    baseCurrency,
    autoRefresh,
  });

  const {
    selectedDataPoint,
    setSelectedDataPoint,
    isZoomed,
    resetZoom,
  } = useChartInteractions();

  const handleDataPointClick = (point: NetWorthPoint) => {
    setSelectedDataPoint(point);
  };

  const handleRefresh = async () => {
    await refresh();
  };

  return (
    <div className="container mx-auto px-4 py-8">
      <div className="mb-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-2">Net Worth Analysis</h1>
        <p className="text-gray-600">
          Track your financial progress over time with interactive net worth visualization
        </p>
      </div>

      {/* Controls */}
      <div className="bg-white rounded-lg shadow-sm border p-4 mb-6">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="flex items-center gap-4">
            <button
              onClick={handleRefresh}
              disabled={loading}
              className="px-4 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50 disabled:cursor-not-allowed flex items-center gap-2"
            >
              {loading ? (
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

            <label className="flex items-center gap-2">
              <input
                type="checkbox"
                checked={autoRefresh}
                onChange={(e) => setAutoRefresh(e.target.checked)}
                className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
              />
              <span className="text-sm text-gray-700">Auto-refresh (5 min)</span>
            </label>

            {isZoomed && (
              <button
                onClick={resetZoom}
                className="px-3 py-1 text-sm bg-gray-100 text-gray-700 rounded hover:bg-gray-200"
              >
                Reset Zoom
              </button>
            )}
          </div>

          <div className="text-sm text-gray-500">
            {lastUpdated && (
              <span>Last updated: {lastUpdated.toLocaleTimeString()}</span>
            )}
          </div>
        </div>
      </div>

      {/* Error Display */}
      {error && (
        <div className="bg-red-50 border border-red-200 rounded-lg p-4 mb-6">
          <div className="flex items-center gap-2">
            <svg className="w-5 h-5 text-red-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
            <span className="text-red-800 font-medium">Error loading net worth data</span>
          </div>
          <p className="text-red-700 mt-1">{error}</p>
        </div>
      )}

      {/* Chart */}
      <div className="mb-6">
        <NetWorthChart
          data={data}
          baseCurrency={baseCurrency}
          onDataPointClick={handleDataPointClick}
          height={500}
          className="w-full"
        />
      </div>

      {/* Selected Data Point Details */}
      {selectedDataPoint && (
        <div className="bg-white rounded-lg shadow-sm border p-6">
          <h3 className="text-lg font-semibold text-gray-900 mb-4">
            Data Point Details
          </h3>
          
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
            <div>
              <h4 className="font-medium text-gray-700 mb-2">Summary</h4>
              <div className="space-y-2">
                <div className="flex justify-between">
                  <span className="text-gray-600">Date:</span>
                  <span className="font-medium">
                    {new Date(selectedDataPoint.date).toLocaleDateString('en-US', {
                      weekday: 'long',
                      year: 'numeric',
                      month: 'long',
                      day: 'numeric',
                    })}
                  </span>
                </div>
                <div className="flex justify-between">
                  <span className="text-gray-600">Net Worth:</span>
                  <span className="font-medium text-green-600">
                    {new Intl.NumberFormat('en-US', {
                      style: 'currency',
                      currency: selectedDataPoint.currency_code,
                    }).format(selectedDataPoint.value)}
                  </span>
                </div>
              </div>
            </div>

            {selectedDataPoint.account_breakdown && Object.keys(selectedDataPoint.account_breakdown).length > 0 && (
              <div>
                <h4 className="font-medium text-gray-700 mb-2">Account Breakdown</h4>
                <div className="space-y-1 max-h-48 overflow-y-auto">
                  {Object.entries(selectedDataPoint.account_breakdown)
                    .sort(([, a], [, b]) => Math.abs(b) - Math.abs(a))
                    .map(([accountId, balance]) => (
                      <div key={accountId} className="flex justify-between text-sm">
                        <span className="text-gray-600">Account {accountId}:</span>
                        <span className={`font-medium ${balance >= 0 ? 'text-green-600' : 'text-red-600'}`}>
                          {new Intl.NumberFormat('en-US', {
                            style: 'currency',
                            currency: selectedDataPoint.currency_code,
                          }).format(balance)}
                        </span>
                      </div>
                    ))}
                </div>
              </div>
            )}
          </div>

          <button
            onClick={() => setSelectedDataPoint(null)}
            className="mt-4 px-4 py-2 text-sm bg-gray-100 text-gray-700 rounded hover:bg-gray-200"
          >
            Close Details
          </button>
        </div>
      )}

      {/* Summary Statistics */}
      {data.length > 0 && (
        <div className="bg-white rounded-lg shadow-sm border p-6 mt-6">
          <h3 className="text-lg font-semibold text-gray-900 mb-4">Summary Statistics</h3>
          
          <div className="grid grid-cols-1 md:grid-cols-4 gap-4">
            <div className="text-center">
              <div className="text-2xl font-bold text-blue-600">
                {new Intl.NumberFormat('en-US', {
                  style: 'currency',
                  currency: baseCurrency,
                  notation: 'compact',
                }).format(data[data.length - 1]?.value || 0)}
              </div>
              <div className="text-sm text-gray-600">Current Net Worth</div>
            </div>
            
            <div className="text-center">
              <div className="text-2xl font-bold text-green-600">
                {new Intl.NumberFormat('en-US', {
                  style: 'currency',
                  currency: baseCurrency,
                  notation: 'compact',
                }).format(Math.max(...data.map(d => d.value)))}
              </div>
              <div className="text-sm text-gray-600">Peak Value</div>
            </div>
            
            <div className="text-center">
              <div className="text-2xl font-bold text-red-600">
                {new Intl.NumberFormat('en-US', {
                  style: 'currency',
                  currency: baseCurrency,
                  notation: 'compact',
                }).format(Math.min(...data.map(d => d.value)))}
              </div>
              <div className="text-sm text-gray-600">Lowest Value</div>
            </div>
            
            <div className="text-center">
              <div className="text-2xl font-bold text-gray-900">
                {data.length > 1 && data[0]!.value !== 0 ? (
                  <>
                    {((data[data.length - 1]!.value - data[0]!.value) / data[0]!.value * 100).toFixed(1)}%
                  </>
                ) : (
                  'N/A'
                )}
              </div>
              <div className="text-sm text-gray-600">Total Change</div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};

export default NetWorthPage;