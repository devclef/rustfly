import { useState, useMemo } from 'react';
import { Account, AccountType } from '@/types';
import AccountTreeNode from './AccountTreeNode.tsx';
import AccountTreeSearch from './AccountTreeSearch.tsx';
import AccountSelectionManager from './AccountSelectionManager.tsx';
import { validateAccountSelection } from '@/utils/accountValidation';

interface AccountTreeProps {
  accounts: Account[];
  selectedAccountIds: number[];
  onSelectionChange: (selectedIds: number[]) => void;
  onSave?: () => Promise<void>;
  loading?: boolean;
  showManagement?: boolean;
}

interface GroupedAccounts {
  [key: string]: Account[];
}

const AccountTree = ({
  accounts,
  selectedAccountIds,
  onSelectionChange,
  onSave,
  loading = false,
  showManagement = false,
}: AccountTreeProps) => {
  const [searchQuery, setSearchQuery] = useState('');
  const [expandedGroups, setExpandedGroups] = useState<Set<string>>(
    new Set(Object.values(AccountType))
  );
  const [filterType, setFilterType] = useState<AccountType | 'all'>('all');

  // Group accounts by type
  const groupedAccounts = useMemo<GroupedAccounts>(() => {
    const filtered = accounts.filter((account) => {
      const matchesSearch = account.name
        .toLowerCase()
        .includes(searchQuery.toLowerCase());
      const matchesType = filterType === 'all' || account.account_type === filterType;
      return matchesSearch && matchesType;
    });

    return filtered.reduce<GroupedAccounts>((groups, account) => {
      const type = account.account_type;
      if (!groups[type]) {
        groups[type] = [];
      }
      groups[type].push(account);
      return groups;
    }, {});
  }, [accounts, searchQuery, filterType]);

  // Calculate selection statistics and validation
  const selectionStats = useMemo(() => {
    const selectedAccounts = accounts.filter((acc) =>
      selectedAccountIds.includes(acc.id)
    );
    const totalBalance = selectedAccounts.reduce(
      (sum, acc) => sum + acc.current_balance,
      0
    );
    const validation = validateAccountSelection(accounts, selectedAccountIds);
    
    return {
      count: selectedAccounts.length,
      total: accounts.length,
      totalBalance,
      validation,
    };
  }, [accounts, selectedAccountIds]);

  const toggleGroup = (groupName: string) => {
    setExpandedGroups((prev) => {
      const newSet = new Set(prev);
      if (newSet.has(groupName)) {
        newSet.delete(groupName);
      } else {
        newSet.add(groupName);
      }
      return newSet;
    });
  };

  const handleAccountToggle = (accountId: number) => {
    const newSelection = selectedAccountIds.includes(accountId)
      ? selectedAccountIds.filter((id) => id !== accountId)
      : [...selectedAccountIds, accountId];
    onSelectionChange(newSelection);
  };

  const handleGroupToggle = (groupAccounts: Account[]) => {
    const groupAccountIds = groupAccounts.map((acc) => acc.id);
    const allSelected = groupAccountIds.every((id) =>
      selectedAccountIds.includes(id)
    );

    if (allSelected) {
      // Deselect all accounts in this group
      const newSelection = selectedAccountIds.filter(
        (id) => !groupAccountIds.includes(id)
      );
      onSelectionChange(newSelection);
    } else {
      // Select all accounts in this group
      const newSelection = [
        ...selectedAccountIds,
        ...groupAccountIds.filter((id) => !selectedAccountIds.includes(id)),
      ];
      onSelectionChange(newSelection);
    }
  };

  const handleSelectAll = () => {
    if (selectedAccountIds.length === accounts.length) {
      onSelectionChange([]);
    } else {
      onSelectionChange(accounts.map((acc) => acc.id));
    }
  };

  const getAccountTypeLabel = (type: AccountType): string => {
    const labels: Record<AccountType, string> = {
      [AccountType.Asset]: 'Assets',
      [AccountType.Liability]: 'Liabilities',
      [AccountType.Revenue]: 'Revenue',
      [AccountType.Expense]: 'Expenses',
    };
    return labels[type] || type;
  };

  if (loading) {
    return (
      <div className="flex justify-center items-center py-8">
        <div className="animate-spin rounded-full h-8 w-8 border-b-2 border-blue-600"></div>
      </div>
    );
  }

  if (accounts.length === 0) {
    return (
      <div className="text-center py-8 text-gray-500">
        <p>No accounts found. Please configure your Firefly III connection.</p>
      </div>
    );
  }

  return (
    <div className="space-y-4">
      {/* Search and Filter */}
      <AccountTreeSearch
        searchQuery={searchQuery}
        onSearchChange={setSearchQuery}
        filterType={filterType}
        onFilterChange={setFilterType}
      />

      {/* Selection Summary */}
      <div className={`border rounded-lg p-4 ${
        selectionStats.validation.isValid 
          ? 'bg-blue-50 border-blue-200' 
          : 'bg-red-50 border-red-200'
      }`}>
        <div className="flex justify-between items-center">
          <div>
            <p className={`text-sm font-medium ${
              selectionStats.validation.isValid ? 'text-blue-900' : 'text-red-900'
            }`}>
              {selectionStats.count} of {selectionStats.total} accounts selected
            </p>
            <p className={`text-xs mt-1 ${
              selectionStats.validation.isValid ? 'text-blue-700' : 'text-red-700'
            }`}>
              Total Balance: {selectionStats.totalBalance.toFixed(2)}
            </p>
            {/* Validation Messages */}
            {selectionStats.validation.errors.length > 0 && (
              <div className="mt-2">
                {selectionStats.validation.errors.map((error, index) => (
                  <p key={index} className="text-xs text-red-600">• {error}</p>
                ))}
              </div>
            )}
            {selectionStats.validation.warnings.length > 0 && (
              <div className="mt-2">
                {selectionStats.validation.warnings.map((warning, index) => (
                  <p key={index} className="text-xs text-yellow-600">⚠ {warning}</p>
                ))}
              </div>
            )}
          </div>
          <button
            onClick={handleSelectAll}
            className={`px-3 py-1 text-sm font-medium rounded transition-colors ${
              selectionStats.validation.isValid
                ? 'text-blue-700 hover:text-blue-900 hover:bg-blue-100'
                : 'text-red-700 hover:text-red-900 hover:bg-red-100'
            }`}
          >
            {selectedAccountIds.length === accounts.length
              ? 'Deselect All'
              : 'Select All'}
          </button>
        </div>
      </div>

      {/* Account Groups */}
      <div className="space-y-2">
        {Object.entries(groupedAccounts).map(([type, groupAccounts]) => {
          const isExpanded = expandedGroups.has(type);
          const groupAccountIds = groupAccounts.map((acc) => acc.id);
          const selectedCount = groupAccountIds.filter((id) =>
            selectedAccountIds.includes(id)
          ).length;
          const allSelected = selectedCount === groupAccounts.length;
          const someSelected = selectedCount > 0 && !allSelected;

          return (
            <div key={type} className="border border-gray-200 rounded-lg overflow-hidden">
              {/* Group Header */}
              <div className="bg-gray-50 px-4 py-3 flex items-center justify-between">
                <div className="flex items-center space-x-3">
                  <input
                    type="checkbox"
                    checked={allSelected}
                    ref={(el) => {
                      if (el) el.indeterminate = someSelected;
                    }}
                    onChange={() => handleGroupToggle(groupAccounts)}
                    className="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
                  />
                  <button
                    onClick={() => toggleGroup(type)}
                    className="flex items-center space-x-2 text-sm font-medium text-gray-900 hover:text-gray-700"
                  >
                    <span
                      className={`transform transition-transform ${
                        isExpanded ? 'rotate-90' : ''
                      }`}
                    >
                      ▶
                    </span>
                    <span>{getAccountTypeLabel(type as AccountType)}</span>
                    <span className="text-gray-500">
                      ({selectedCount}/{groupAccounts.length})
                    </span>
                  </button>
                </div>
              </div>

              {/* Group Accounts */}
              {isExpanded && (
                <div className="bg-white">
                  {groupAccounts.map((account) => (
                    <AccountTreeNode
                      key={account.id}
                      account={account}
                      isSelected={selectedAccountIds.includes(account.id)}
                      onToggle={handleAccountToggle}
                    />
                  ))}
                </div>
              )}
            </div>
          );
        })}
      </div>

      {/* No Results Message */}
      {Object.keys(groupedAccounts).length === 0 && (
        <div className="text-center py-8 text-gray-500">
          <p>No accounts match your search criteria.</p>
        </div>
      )}

      {/* Selection Management */}
      {showManagement && onSave && (
        <div className="border-t border-gray-200 pt-6">
          <h3 className="text-lg font-medium text-gray-900 mb-4">Selection Management</h3>
          <AccountSelectionManager
            accounts={accounts}
            selectedAccountIds={selectedAccountIds}
            onSelectionChange={onSelectionChange}
            onSave={onSave}
          />
        </div>
      )}
    </div>
  );
};

export default AccountTree;
