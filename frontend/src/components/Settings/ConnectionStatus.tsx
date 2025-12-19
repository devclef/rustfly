import React, { useState, useEffect } from 'react';
import { useApi } from '@/hooks/useApi';
import { apiRequest } from '@/services/api';
import LoadingSpinner from '@/components/Layout/LoadingSpinner';

interface ConnectionHealth {
  database: {
    connected: boolean;
    response_time_ms?: number;
    error?: string;
    last_checked: string;
  };
  api: {
    connected: boolean;
    response_time_ms?: number;
    error?: string;
    last_checked: string;
  };
  preferred_source: 'database' | 'api';
  active_source: 'database' | 'api';
}

interface ConnectionStatusProps {
  compact?: boolean;
  showDetails?: boolean;
  autoRefresh?: boolean;
  refreshInterval?: number;
}

const ConnectionStatus: React.FC<ConnectionStatusProps> = ({
  compact = false,
  showDetails = true,
  autoRefresh = true,
  refreshInterval = 30000, // 30 seconds
}) => {
  const [lastRefresh, setLastRefresh] = useState<Date>(new Date());

  const fetchConnectionHealth = async (): Promise<ConnectionHealth> => {
    const response = await apiRequest({
      method: 'GET',
      url: '/health/connections',
    });
    return response.data as ConnectionHealth;
  };

  const { data: health, loading, error, refetch } = useApi(
    fetchConnectionHealth,
    []
  );

  // Auto-refresh functionality
  useEffect(() => {
    if (!autoRefresh) return;

    const interval = setInterval(() => {
      refetch();
      setLastRefresh(new Date());
    }, refreshInterval);

    return () => clearInterval(interval);
  }, [autoRefresh, refreshInterval, refetch]);

  const getStatusColor = (connected: boolean) => {
    return connected ? 'text-green-600' : 'text-red-600';
  };

  const getStatusBgColor = (connected: boolean) => {
    return connected ? 'bg-green-100' : 'bg-red-100';
  };

  const getStatusIcon = (connected: boolean) => {
    return connected ? '✅' : '❌';
  };

  const formatResponseTime = (ms?: number) => {
    if (!ms) return 'N/A';
    return `${ms}ms`;
  };

  const formatLastChecked = (timestamp: string) => {
    const date = new Date(timestamp);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffSeconds = Math.floor(diffMs / 1000);
    const diffMinutes = Math.floor(diffSeconds / 60);

    if (diffSeconds < 60) {
      return `${diffSeconds}s ago`;
    } else if (diffMinutes < 60) {
      return `${diffMinutes}m ago`;
    } else {
      return date.toLocaleTimeString();
    }
  };

  if (loading && !health) {
    return (
      <div className="flex items-center space-x-2">
        <LoadingSpinner size="sm" />
        <span className="text-sm text-gray-500">Checking connections...</span>
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex items-center space-x-2 text-red-600">
        <span>⚠️</span>
        <span className="text-sm">Unable to check connection status</span>
        <button
          onClick={refetch}
          className="text-xs underline hover:no-underline"
        >
          Retry
        </button>
      </div>
    );
  }

  if (!health) {
    return null;
  }

  if (compact) {
    return (
      <div className="flex items-center space-x-2">
        <div className={`w-3 h-3 rounded-full ${
          health.active_source === 'database' 
            ? getStatusBgColor(health.database.connected).replace('bg-', 'bg-')
            : getStatusBgColor(health.api.connected).replace('bg-', 'bg-')
        }`} />
        <span className="text-sm text-gray-700">
          {health.active_source === 'database' ? 'Database' : 'API'} 
          {health.active_source === 'database' ? 
            (health.database.connected ? ' Connected' : ' Disconnected') :
            (health.api.connected ? ' Connected' : ' Disconnected')
          }
        </span>
      </div>
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex items-center justify-between">
        <h3 className="text-lg font-medium text-gray-900">Connection Status</h3>
        <div className="flex items-center space-x-2 text-sm text-gray-500">
          <span>Last updated: {formatLastChecked(lastRefresh.toISOString())}</span>
          <button
            onClick={() => {
              refetch();
              setLastRefresh(new Date());
            }}
            className="text-blue-600 hover:text-blue-700 underline"
          >
            Refresh
          </button>
        </div>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {/* Database Connection */}
        <div className={`p-4 rounded-lg border-2 ${
          health.active_source === 'database' ? 'border-blue-200 bg-blue-50' : 'border-gray-200 bg-gray-50'
        }`}>
          <div className="flex items-center justify-between mb-2">
            <div className="flex items-center space-x-2">
              <span className="text-lg">{getStatusIcon(health.database.connected)}</span>
              <h4 className="font-medium text-gray-900">Database</h4>
              {health.active_source === 'database' && (
                <span className="px-2 py-1 text-xs bg-blue-100 text-blue-800 rounded-full">
                  Active
                </span>
              )}
            </div>
            <span className={`text-sm font-medium ${getStatusColor(health.database.connected)}`}>
              {health.database.connected ? 'Connected' : 'Disconnected'}
            </span>
          </div>

          {showDetails && (
            <div className="space-y-1 text-sm text-gray-600">
              <div className="flex justify-between">
                <span>Response Time:</span>
                <span>{formatResponseTime(health.database.response_time_ms)}</span>
              </div>
              <div className="flex justify-between">
                <span>Last Checked:</span>
                <span>{formatLastChecked(health.database.last_checked)}</span>
              </div>
              {health.database.error && (
                <div className="mt-2 p-2 bg-red-50 border border-red-200 rounded text-red-700 text-xs">
                  {health.database.error}
                </div>
              )}
            </div>
          )}
        </div>

        {/* API Connection */}
        <div className={`p-4 rounded-lg border-2 ${
          health.active_source === 'api' ? 'border-blue-200 bg-blue-50' : 'border-gray-200 bg-gray-50'
        }`}>
          <div className="flex items-center justify-between mb-2">
            <div className="flex items-center space-x-2">
              <span className="text-lg">{getStatusIcon(health.api.connected)}</span>
              <h4 className="font-medium text-gray-900">API</h4>
              {health.active_source === 'api' && (
                <span className="px-2 py-1 text-xs bg-blue-100 text-blue-800 rounded-full">
                  Active
                </span>
              )}
            </div>
            <span className={`text-sm font-medium ${getStatusColor(health.api.connected)}`}>
              {health.api.connected ? 'Connected' : 'Disconnected'}
            </span>
          </div>

          {showDetails && (
            <div className="space-y-1 text-sm text-gray-600">
              <div className="flex justify-between">
                <span>Response Time:</span>
                <span>{formatResponseTime(health.api.response_time_ms)}</span>
              </div>
              <div className="flex justify-between">
                <span>Last Checked:</span>
                <span>{formatLastChecked(health.api.last_checked)}</span>
              </div>
              {health.api.error && (
                <div className="mt-2 p-2 bg-red-50 border border-red-200 rounded text-red-700 text-xs">
                  {health.api.error}
                </div>
              )}
            </div>
          )}
        </div>
      </div>

      {/* Data source info */}
      <div className="p-3 bg-blue-50 border border-blue-200 rounded-lg">
        <div className="flex items-center space-x-2 text-sm">
          <span className="font-medium text-blue-900">Data Source:</span>
          <span className="text-blue-700">
            Currently using {health.active_source === 'database' ? 'database' : 'API'} connection
            {health.preferred_source !== health.active_source && (
              <span className="text-blue-600">
                {' '}(preferred: {health.preferred_source}, fallback active)
              </span>
            )}
          </span>
        </div>
      </div>
    </div>
  );
};

export default ConnectionStatus;