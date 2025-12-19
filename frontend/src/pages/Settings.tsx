import { useState } from 'react';
import ConnectionConfig from '@/components/Settings/ConnectionConfig';
import ConnectionStatus from '@/components/Settings/ConnectionStatus';

const Settings = () => {
  const [activeTab, setActiveTab] = useState<'connection' | 'preferences' | 'about'>('connection');

  const renderTabContent = () => {
    switch (activeTab) {
      case 'connection':
        return (
          <div className="space-y-8">
            <ConnectionStatus />
            <ConnectionConfig />
          </div>
        );
      case 'preferences':
        return (
          <div className="bg-white rounded-lg shadow p-6">
            <h2 className="text-lg font-semibold text-gray-900 mb-4">User Preferences</h2>
            <p className="text-gray-600">User preferences and application settings will be available here.</p>
          </div>
        );
      case 'about':
        return (
          <div className="bg-white rounded-lg shadow p-6">
            <h2 className="text-lg font-semibold text-gray-900 mb-4">About</h2>
            <div className="space-y-4 text-sm text-gray-600">
              <div>
                <h3 className="font-medium text-gray-900">Firefly III Reporting Application</h3>
                <p>Enhanced reporting and visualization for Firefly III</p>
              </div>
              <div>
                <h3 className="font-medium text-gray-900">Version</h3>
                <p>1.0.0</p>
              </div>
              <div>
                <h3 className="font-medium text-gray-900">Features</h3>
                <ul className="list-disc list-inside space-y-1 ml-4">
                  <li>Net worth tracking and visualization</li>
                  <li>Income vs expenses analysis</li>
                  <li>Category breakdown reports</li>
                  <li>Account balance history</li>
                  <li>Flexible account selection</li>
                  <li>Multiple data source support (Database/API)</li>
                  <li>Real-time data refresh</li>
                  <li>Export capabilities (PDF, CSV)</li>
                </ul>
              </div>
            </div>
          </div>
        );
      default:
        return null;
    }
  };

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-900">Settings</h1>
        <p className="text-gray-600 mt-1">Configure your Firefly III reporting application</p>
      </div>

      {/* Tab navigation */}
      <div className="border-b border-gray-200">
        <nav className="-mb-px flex space-x-8">
          <button
            onClick={() => setActiveTab('connection')}
            className={`py-2 px-1 border-b-2 font-medium text-sm ${
              activeTab === 'connection'
                ? 'border-blue-500 text-blue-600'
                : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
            }`}
          >
            Connection
          </button>
          <button
            onClick={() => setActiveTab('preferences')}
            className={`py-2 px-1 border-b-2 font-medium text-sm ${
              activeTab === 'preferences'
                ? 'border-blue-500 text-blue-600'
                : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
            }`}
          >
            Preferences
          </button>
          <button
            onClick={() => setActiveTab('about')}
            className={`py-2 px-1 border-b-2 font-medium text-sm ${
              activeTab === 'about'
                ? 'border-blue-500 text-blue-600'
                : 'border-transparent text-gray-500 hover:text-gray-700 hover:border-gray-300'
            }`}
          >
            About
          </button>
        </nav>
      </div>

      {/* Tab content */}
      {renderTabContent()}
    </div>
  );
};

export default Settings;