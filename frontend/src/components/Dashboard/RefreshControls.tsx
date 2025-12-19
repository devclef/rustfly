import React from 'react';

interface RefreshControlsProps {
  autoRefresh: boolean;
  refreshInterval: number;
  onToggleAutoRefresh: () => void;
  onRefreshIntervalChange: (interval: number) => void;
  onManualRefresh: () => void;
  isLoading?: boolean;
}

const RefreshControls: React.FC<RefreshControlsProps> = ({
  autoRefresh,
  refreshInterval,
  onToggleAutoRefresh,
  onRefreshIntervalChange,
  onManualRefresh,
  isLoading = false,
}) => {
  const intervalOptions = [
    { value: 10000, label: '10 seconds' },
    { value: 30000, label: '30 seconds' },
    { value: 60000, label: '1 minute' },
    { value: 300000, label: '5 minutes' },
    { value: 900000, label: '15 minutes' },
  ];

  return (
    <div className="flex items-center space-x-4 p-4 bg-gray-50 rounded-lg">
      <div className="flex items-center space-x-2">
        <button
          onClick={onManualRefresh}
          disabled={isLoading}
          className={`
            px-3 py-2 text-sm font-medium rounded-md transition-colors
            ${isLoading 
              ? 'bg-gray-300 text-gray-500 cursor-not-allowed' 
              : 'bg-blue-600 text-white hover:bg-blue-700'
            }
          `}
        >
          {isLoading ? (
            <div className="flex items-center space-x-2">
              <div className="w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />
              <span>Refreshing...</span>
            </div>
          ) : (
            <div className="flex items-center space-x-2">
              <span>🔄</span>
              <span>Refresh</span>
            </div>
          )}
        </button>
      </div>

      <div className="flex items-center space-x-2">
        <label className="flex items-center space-x-2 text-sm">
          <input
            type="checkbox"
            checked={autoRefresh}
            onChange={onToggleAutoRefresh}
            className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
          />
          <span className="text-gray-700">Auto-refresh</span>
        </label>
      </div>

      {autoRefresh && (
        <div className="flex items-center space-x-2">
          <label htmlFor="refresh-interval" className="text-sm text-gray-700">
            Every:
          </label>
          <select
            id="refresh-interval"
            value={refreshInterval}
            onChange={(e) => onRefreshIntervalChange(Number(e.target.value))}
            className="text-sm border border-gray-300 rounded-md px-2 py-1 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          >
            {intervalOptions.map((option) => (
              <option key={option.value} value={option.value}>
                {option.label}
              </option>
            ))}
          </select>
        </div>
      )}

      {autoRefresh && (
        <div className="flex items-center space-x-1 text-sm text-gray-500">
          <div className="w-2 h-2 bg-green-500 rounded-full animate-pulse" />
          <span>Live</span>
        </div>
      )}
    </div>
  );
};

export default RefreshControls;