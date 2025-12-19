import React, { useState, useEffect } from 'react';
import { useApiCall } from '@/hooks/useApi';
import { apiRequest } from '@/services/api';
import LoadingSpinner from '@/components/Layout/LoadingSpinner';

interface ConnectionConfig {
  database?: {
    host: string;
    port: number;
    database: string;
    username: string;
    password: string;
    ssl_mode?: string;
  };
  api?: {
    base_url: string;
    access_token: string;
    timeout?: number;
  };
  preferred_source: 'database' | 'api';
}

interface ConnectionStatus {
  database: {
    connected: boolean;
    error?: string;
    last_tested?: string;
  };
  api: {
    connected: boolean;
    error?: string;
    last_tested?: string;
  };
}

const ConnectionConfig: React.FC = () => {
  const [config, setConfig] = useState<ConnectionConfig>({
    preferred_source: 'database',
  });
  const [connectionStatus, setConnectionStatus] = useState<ConnectionStatus>({
    database: { connected: false },
    api: { connected: false },
  });
  const [activeTab, setActiveTab] = useState<'database' | 'api'>('database');
  const [showPasswords, setShowPasswords] = useState(false);

  const { execute: saveConfig, loading: saving, error: saveError } = useApiCall<void>();
  const { execute: testConnection, loading: testing } = useApiCall<ConnectionStatus>();
  const { execute: loadConfig, loading: loading } = useApiCall<ConnectionConfig>();

  // Load existing configuration on mount
  useEffect(() => {
    const fetchConfig = async () => {
      try {
        const result = await loadConfig(async () => {
          const response = await apiRequest({ method: 'GET', url: '/config/connection' });
          return response.data as ConnectionConfig;
        });
        if (result) {
          setConfig(result);
        }
      } catch (error) {
        console.error('Failed to load connection config:', error);
      }
    };

    fetchConfig();
  }, [loadConfig]);

  const handleConfigChange = (section: 'database' | 'api', field: string, value: string | number) => {
    setConfig(prev => ({
      ...prev,
      [section]: {
        ...prev[section],
        [field]: value,
      },
    }));
  };

  const handleSaveConfig = async () => {
    try {
      await saveConfig(async () => {
        await apiRequest({
          method: 'POST',
          url: '/config/connection',
          data: config,
        });
      });
      
      // Test connections after saving
      await handleTestConnections();
    } catch (error) {
      console.error('Failed to save config:', error);
    }
  };

  const handleTestConnections = async () => {
    try {
      const result = await testConnection(async () => {
        const response = await apiRequest({
          method: 'POST',
          url: '/config/connection/test',
          data: config,
        });
        return response.data as ConnectionStatus;
      });
      
      if (result) {
        setConnectionStatus(result);
      }
    } catch (error) {
      console.error('Failed to test connections:', error);
    }
  };

  const renderDatabaseConfig = () => (
    <div className="space-y-4">
      <div className="grid grid-cols-2 gap-4">
        <div>
          <label htmlFor="db-host" className="block text-sm font-medium text-gray-700 mb-1">
            Host
          </label>
          <input
            type="text"
            id="db-host"
            value={config.database?.host || ''}
            onChange={(e) => handleConfigChange('database', 'host', e.target.value)}
            placeholder="localhost"
            className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          />
        </div>
        <div>
          <label htmlFor="db-port" className="block text-sm font-medium text-gray-700 mb-1">
            Port
          </label>
          <input
            type="number"
            id="db-port"
            value={config.database?.port || ''}
            onChange={(e) => handleConfigChange('database', 'port', parseInt(e.target.value) || 5432)}
            placeholder="5432"
            className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          />
        </div>
      </div>

      <div>
        <label htmlFor="db-name" className="block text-sm font-medium text-gray-700 mb-1">
          Database Name
        </label>
        <input
          type="text"
          id="db-name"
          value={config.database?.database || ''}
          onChange={(e) => handleConfigChange('database', 'database', e.target.value)}
          placeholder="firefly"
          className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        />
      </div>

      <div className="grid grid-cols-2 gap-4">
        <div>
          <label htmlFor="db-username" className="block text-sm font-medium text-gray-700 mb-1">
            Username
          </label>
          <input
            type="text"
            id="db-username"
            value={config.database?.username || ''}
            onChange={(e) => handleConfigChange('database', 'username', e.target.value)}
            placeholder="firefly"
            className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          />
        </div>
        <div>
          <label htmlFor="db-password" className="block text-sm font-medium text-gray-700 mb-1">
            Password
          </label>
          <div className="relative">
            <input
              type={showPasswords ? 'text' : 'password'}
              id="db-password"
              value={config.database?.password || ''}
              onChange={(e) => handleConfigChange('database', 'password', e.target.value)}
              placeholder="••••••••"
              className="block w-full border border-gray-300 rounded-md px-3 py-2 pr-10 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            />
            <button
              type="button"
              onClick={() => setShowPasswords(!showPasswords)}
              className="absolute inset-y-0 right-0 pr-3 flex items-center text-gray-400 hover:text-gray-600"
            >
              {showPasswords ? '🙈' : '👁️'}
            </button>
          </div>
        </div>
      </div>

      <div>
        <label htmlFor="db-ssl" className="block text-sm font-medium text-gray-700 mb-1">
          SSL Mode
        </label>
        <select
          id="db-ssl"
          value={config.database?.ssl_mode || 'prefer'}
          onChange={(e) => handleConfigChange('database', 'ssl_mode', e.target.value)}
          className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        >
          <option value="disable">Disable</option>
          <option value="allow">Allow</option>
          <option value="prefer">Prefer</option>
          <option value="require">Require</option>
          <option value="verify-ca">Verify CA</option>
          <option value="verify-full">Verify Full</option>
        </select>
      </div>
    </div>
  );

  const renderApiConfig = () => (
    <div className="space-y-4">
      <div>
        <label htmlFor="api-url" className="block text-sm font-medium text-gray-700 mb-1">
          Firefly III Base URL
        </label>
        <input
          type="url"
          id="api-url"
          value={config.api?.base_url || ''}
          onChange={(e) => handleConfigChange('api', 'base_url', e.target.value)}
          placeholder="https://your-firefly-instance.com"
          className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        />
        <p className="text-xs text-gray-500 mt-1">
          The full URL to your Firefly III instance (including https://)
        </p>
      </div>

      <div>
        <label htmlFor="api-token" className="block text-sm font-medium text-gray-700 mb-1">
          Personal Access Token
        </label>
        <div className="relative">
          <input
            type={showPasswords ? 'text' : 'password'}
            id="api-token"
            value={config.api?.access_token || ''}
            onChange={(e) => handleConfigChange('api', 'access_token', e.target.value)}
            placeholder="••••••••••••••••••••••••••••••••"
            className="block w-full border border-gray-300 rounded-md px-3 py-2 pr-10 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          />
          <button
            type="button"
            onClick={() => setShowPasswords(!showPasswords)}
            className="absolute inset-y-0 right-0 pr-3 flex items-center text-gray-400 hover:text-gray-600"
          >
            {showPasswords ? '🙈' : '👁️'}
          </button>
        </div>
        <p className="text-xs text-gray-500 mt-1">
          Generate this token in your Firefly III Profile → OAuth → Personal Access Tokens
        </p>
      </div>

      <div>
        <label htmlFor="api-timeout" className="block text-sm font-medium text-gray-700 mb-1">
          Request Timeout (seconds)
        </label>
        <input
          type="number"
          id="api-timeout"
          value={config.api?.timeout || 30}
          onChange={(e) => handleConfigChange('api', 'timeout', parseInt(e.target.value) || 30)}
          min="5"
          max="300"
          className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        />
      </div>
    </div>
  );

  const renderConnectionStatus = (type: 'database' | 'api') => {
    const status = connectionStatus[type];
    
    return (
      <div className={`p-3 rounded-md ${status.connected ? 'bg-green-50 border border-green-200' : 'bg-red-50 border border-red-200'}`}>
        <div className="flex items-center space-x-2">
          <div className={`w-3 h-3 rounded-full ${status.connected ? 'bg-green-500' : 'bg-red-500'}`} />
          <span className={`text-sm font-medium ${status.connected ? 'text-green-800' : 'text-red-800'}`}>
            {status.connected ? 'Connected' : 'Disconnected'}
          </span>
          {status.last_tested && (
            <span className="text-xs text-gray-500">
              Last tested: {new Date(status.last_tested).toLocaleString()}
            </span>
          )}
        </div>
        {status.error && (
          <p className="text-sm text-red-600 mt-1">{status.error}</p>
        )}
      </div>
    );
  };

  if (loading) {
    return (
      <div className="flex items-center justify-center py-8">
        <LoadingSpinner size="lg" />
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-lg font-semibold text-gray-900 mb-2">Connection Configuration</h2>
        <p className="text-sm text-gray-600">
          Configure how the reporting application connects to your Firefly III instance.
          Database connection provides better performance, while API access is more secure.
        </p>
      </div>

      {/* Preferred source selection */}
      <div>
        <label className="block text-sm font-medium text-gray-700 mb-2">
          Preferred Data Source
        </label>
        <div className="flex space-x-4">
          <label className="flex items-center">
            <input
              type="radio"
              value="database"
              checked={config.preferred_source === 'database'}
              onChange={(e) => setConfig(prev => ({ ...prev, preferred_source: e.target.value as 'database' | 'api' }))}
              className="mr-2"
            />
            <span className="text-sm">Database (faster)</span>
          </label>
          <label className="flex items-center">
            <input
              type="radio"
              value="api"
              checked={config.preferred_source === 'api'}
              onChange={(e) => setConfig(prev => ({ ...prev, preferred_source: e.target.value as 'database' | 'api' }))}
              className="mr-2"
            />
            <span className="text-sm">API (more secure)</span>
          </label>
        </div>
      </div>

      {/* Tab navigation */}
      <div className="border-b border-gray-200">
        <nav className="-mb-px flex space-x-8">
          <button
            onClick={() => setActiveTab('database')}
            className={`py-2 px-1 border-b-2 font-medium text-sm ${
              activeTab === 'database'
                ? 'border-blue-500 text-blue-600'
                : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
            }`}
          >
            Database Connection
          </button>
          <button
            onClick={() => setActiveTab('api')}
            className={`py-2 px-1 border-b-2 font-medium text-sm ${
              activeTab === 'api'
                ? 'border-blue-500 text-blue-600'
                : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
            }`}
          >
            API Connection
          </button>
        </nav>
      </div>

      {/* Configuration forms */}
      <div className="bg-white rounded-lg border border-gray-200 p-6">
        {activeTab === 'database' ? renderDatabaseConfig() : renderApiConfig()}
        
        {/* Connection status */}
        <div className="mt-6 pt-6 border-t border-gray-200">
          <h3 className="text-sm font-medium text-gray-900 mb-3">Connection Status</h3>
          {renderConnectionStatus(activeTab)}
        </div>
      </div>

      {/* Action buttons */}
      <div className="flex items-center justify-between">
        <button
          onClick={handleTestConnections}
          disabled={testing}
          className={`px-4 py-2 text-sm font-medium rounded-md transition-colors ${
            testing
              ? 'bg-gray-300 text-gray-500 cursor-not-allowed'
              : 'bg-gray-600 text-white hover:bg-gray-700'
          }`}
        >
          {testing ? (
            <div className="flex items-center space-x-2">
              <LoadingSpinner size="sm" />
              <span>Testing...</span>
            </div>
          ) : (
            'Test Connections'
          )}
        </button>

        <div className="flex items-center space-x-3">
          {saveError && (
            <p className="text-sm text-red-600">{saveError}</p>
          )}
          <button
            onClick={handleSaveConfig}
            disabled={saving}
            className={`px-6 py-2 text-sm font-medium rounded-md transition-colors ${
              saving
                ? 'bg-blue-300 text-blue-100 cursor-not-allowed'
                : 'bg-blue-600 text-white hover:bg-blue-700'
            }`}
          >
            {saving ? (
              <div className="flex items-center space-x-2">
                <LoadingSpinner size="sm" />
                <span>Saving...</span>
              </div>
            ) : (
              'Save Configuration'
            )}
          </button>
        </div>
      </div>
    </div>
  );
};

export default ConnectionConfig;