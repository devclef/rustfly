import { useState } from 'react';
import { Account } from '@/types';

interface AccountSelectionManagerProps {
  accounts: Account[];
  selectedAccountIds: number[];
  onSelectionChange: (ids: number[]) => void;
  onSave?: () => Promise<void>;
}

interface SelectionExport {
  version: string;
  timestamp: string;
  selectedAccounts: {
    id: number;
    name: string;
    account_type: string;
  }[];
  metadata: {
    totalAccounts: number;
    selectedCount: number;
    exportedBy: string;
  };
}

const AccountSelectionManager = ({
  accounts,
  selectedAccountIds,
  onSelectionChange,
  onSave: _onSave, // Prefix with underscore to indicate intentionally unused
}: AccountSelectionManagerProps) => {
  const [importing, setImporting] = useState(false);
  const [importError, setImportError] = useState<string | null>(null);
  const [importSuccess, setImportSuccess] = useState(false);

  // Export selection to JSON file
  const handleExport = () => {
    const selectedAccounts = accounts.filter((acc) =>
      selectedAccountIds.includes(acc.id)
    );

    const exportData: SelectionExport = {
      version: '1.0',
      timestamp: new Date().toISOString(),
      selectedAccounts: selectedAccounts.map((acc) => ({
        id: acc.id,
        name: acc.name,
        account_type: acc.account_type,
      })),
      metadata: {
        totalAccounts: accounts.length,
        selectedCount: selectedAccounts.length,
        exportedBy: 'Firefly III Reporting App',
      },
    };

    const blob = new Blob([JSON.stringify(exportData, null, 2)], {
      type: 'application/json',
    });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = `firefly-account-selection-${new Date()
      .toISOString()
      .split('T')[0]}.json`;
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
    URL.revokeObjectURL(url);
  };

  // Import selection from JSON file
  const handleImport = (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    if (!file) return;

    setImporting(true);
    setImportError(null);
    setImportSuccess(false);

    const reader = new FileReader();
    reader.onload = (e) => {
      try {
        const content = e.target?.result as string;
        const importData: SelectionExport = JSON.parse(content);

        // Validate import data structure
        if (!importData.selectedAccounts || !Array.isArray(importData.selectedAccounts)) {
          throw new Error('Invalid file format: missing selectedAccounts array');
        }

        // Extract account IDs from import
        const importedIds = importData.selectedAccounts.map((acc) => acc.id);

        // Validate that imported accounts exist in current account list
        const availableIds = new Set(accounts.map((acc) => acc.id));
        const validIds = importedIds.filter((id) => availableIds.has(id));
        const invalidIds = importedIds.filter((id) => !availableIds.has(id));

        if (invalidIds.length > 0) {
          console.warn(`${invalidIds.length} imported accounts not found in current account list`);
        }

        if (validIds.length === 0) {
          throw new Error('No valid accounts found in import file');
        }

        // Apply the selection
        onSelectionChange(validIds);
        setImportSuccess(true);
        setTimeout(() => setImportSuccess(false), 3000);

        // Show summary
        const summary = `Imported ${validIds.length} accounts${
          invalidIds.length > 0 ? ` (${invalidIds.length} not found)` : ''
        }`;
        console.log(summary);
      } catch (error) {
        setImportError(
          error instanceof Error ? error.message : 'Failed to import selection'
        );
      } finally {
        setImporting(false);
        // Reset file input
        event.target.value = '';
      }
    };

    reader.onerror = () => {
      setImportError('Failed to read file');
      setImporting(false);
    };

    reader.readAsText(file);
  };

  // Generate selection summary statistics
  const getSelectionSummary = () => {
    const selectedAccounts = accounts.filter((acc) =>
      selectedAccountIds.includes(acc.id)
    );

    const byType = selectedAccounts.reduce((acc, account) => {
      acc[account.account_type] = (acc[account.account_type] || 0) + 1;
      return acc;
    }, {} as Record<string, number>);

    const totalBalance = selectedAccounts.reduce(
      (sum, acc) => sum + acc.current_balance,
      0
    );

    return {
      total: selectedAccounts.length,
      byType,
      totalBalance,
      currencies: [...new Set(selectedAccounts.map((acc) => acc.currency_code))],
    };
  };

  const summary = getSelectionSummary();

  return (
    <div className="space-y-4">
      {/* Selection Summary */}
      <div className="bg-gray-50 rounded-lg p-4">
        <h3 className="text-sm font-medium text-gray-900 mb-3">Selection Summary</h3>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-4 text-sm">
          <div>
            <p className="text-gray-500">Total Selected</p>
            <p className="font-medium text-gray-900">
              {summary.total} of {accounts.length}
            </p>
          </div>
          <div>
            <p className="text-gray-500">Assets</p>
            <p className="font-medium text-gray-900">{summary.byType['asset'] || 0}</p>
          </div>
          <div>
            <p className="text-gray-500">Liabilities</p>
            <p className="font-medium text-gray-900">{summary.byType['liability'] || 0}</p>
          </div>
          <div>
            <p className="text-gray-500">Currencies</p>
            <p className="font-medium text-gray-900">{summary.currencies.length}</p>
          </div>
        </div>
        <div className="mt-3 pt-3 border-t border-gray-200">
          <p className="text-xs text-gray-500">
            Combined Balance: {summary.totalBalance.toFixed(2)} (mixed currencies)
          </p>
        </div>
      </div>

      {/* Import/Export Actions */}
      <div className="flex flex-col sm:flex-row gap-3">
        <div className="flex-1">
          <label className="block">
            <input
              type="file"
              accept=".json"
              onChange={handleImport}
              disabled={importing}
              className="hidden"
            />
            <span className="inline-flex items-center justify-center w-full px-4 py-2 border border-gray-300 shadow-sm text-sm font-medium rounded-md text-gray-700 bg-white hover:bg-gray-50 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 disabled:opacity-50 cursor-pointer">
              {importing ? (
                <>
                  <svg
                    className="animate-spin -ml-1 mr-2 h-4 w-4"
                    xmlns="http://www.w3.org/2000/svg"
                    fill="none"
                    viewBox="0 0 24 24"
                  >
                    <circle
                      className="opacity-25"
                      cx="12"
                      cy="12"
                      r="10"
                      stroke="currentColor"
                      strokeWidth="4"
                    ></circle>
                    <path
                      className="opacity-75"
                      fill="currentColor"
                      d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                    ></path>
                  </svg>
                  Importing...
                </>
              ) : (
                <>
                  <svg
                    className="-ml-1 mr-2 h-4 w-4"
                    xmlns="http://www.w3.org/2000/svg"
                    fill="none"
                    viewBox="0 0 24 24"
                    stroke="currentColor"
                  >
                    <path
                      strokeLinecap="round"
                      strokeLinejoin="round"
                      strokeWidth={2}
                      d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M9 19l3 3m0 0l3-3m-3 3V10"
                    />
                  </svg>
                  Import Selection
                </>
              )}
            </span>
          </label>
        </div>

        <button
          onClick={handleExport}
          disabled={selectedAccountIds.length === 0}
          className="inline-flex items-center justify-center px-4 py-2 border border-gray-300 shadow-sm text-sm font-medium rounded-md text-gray-700 bg-white hover:bg-gray-50 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-blue-500 disabled:opacity-50"
        >
          <svg
            className="-ml-1 mr-2 h-4 w-4"
            xmlns="http://www.w3.org/2000/svg"
            fill="none"
            viewBox="0 0 24 24"
            stroke="currentColor"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={2}
              d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12"
            />
          </svg>
          Export Selection
        </button>
      </div>

      {/* Status Messages */}
      {importError && (
        <div className="bg-red-50 border border-red-200 rounded-md p-4">
          <div className="flex">
            <div className="flex-shrink-0">
              <svg
                className="h-5 w-5 text-red-400"
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 20 20"
                fill="currentColor"
              >
                <path
                  fillRule="evenodd"
                  d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z"
                  clipRule="evenodd"
                />
              </svg>
            </div>
            <div className="ml-3">
              <p className="text-sm text-red-800">{importError}</p>
            </div>
          </div>
        </div>
      )}

      {importSuccess && (
        <div className="bg-green-50 border border-green-200 rounded-md p-4">
          <div className="flex">
            <div className="flex-shrink-0">
              <svg
                className="h-5 w-5 text-green-400"
                xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 20 20"
                fill="currentColor"
              >
                <path
                  fillRule="evenodd"
                  d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z"
                  clipRule="evenodd"
                />
              </svg>
            </div>
            <div className="ml-3">
              <p className="text-sm text-green-800">Selection imported successfully!</p>
            </div>
          </div>
        </div>
      )}

      {/* Help Text */}
      <div className="text-xs text-gray-500 space-y-1">
        <p>
          <strong>Export:</strong> Save your current account selection as a JSON file for backup
          or sharing.
        </p>
        <p>
          <strong>Import:</strong> Load a previously exported selection. Only accounts that exist
          in your current Firefly III instance will be selected.
        </p>
      </div>
    </div>
  );
};

export default AccountSelectionManager;