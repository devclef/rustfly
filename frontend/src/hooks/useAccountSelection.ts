import { useState, useEffect, useCallback } from 'react';
import { Account, AccountType } from '@/types';
import { accountsApi, configApi } from '@/services/endpoints';
import { useAppState } from './useAppState';

interface UseAccountSelectionReturn {
  accounts: Account[];
  selectedAccountIds: number[];
  loading: boolean;
  error: string | null;
  setSelectedAccountIds: (ids: number[]) => void;
  refreshAccounts: () => Promise<void>;
  saveSelection: () => Promise<void>;
  loadSelection: () => Promise<void>;
}

export const useAccountSelection = (): UseAccountSelectionReturn => {
  const {
    accounts,
    setAccounts,
    selectedAccounts: selectedAccountIds,
    setSelectedAccounts: setSelectedAccountIds
  } = useAppState();
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  // Load accounts from API
  const refreshAccounts = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);

      const response = await accountsApi.getAccounts();

      if (response.success) {
        setAccounts(response.data);
      } else {
        setError(response.message || 'Failed to load accounts');
      }
    } catch (err: any) {
      setError(err.message || 'Failed to load accounts');
    } finally {
      setLoading(false);
    }
  }, [setAccounts]);

  // Load selection from server configuration
  const loadSelection = useCallback(async () => {
    try {
      const response = await configApi.getConfig();
      if (response.success && response.data.selectedAccounts) {
        setSelectedAccountIds(response.data.selectedAccounts);
      }
    } catch (err) {
      console.warn('Failed to load selection from server');
    }
  }, [setSelectedAccountIds]);

  // Save selection to server configuration
  const saveSelection = useCallback(async () => {
    try {
      await configApi.updateConfig({
        selectedAccounts: selectedAccountIds,
      });
    } catch (err) {
      console.warn('Failed to save selection to server');
      throw err;
    }
  }, [selectedAccountIds]);

  // Initial load
  useEffect(() => {
    const initialize = async () => {
      await refreshAccounts();
      // Load selection from server, but only if we don't already have one
      // or if we want the server to be the source of truth
      if (selectedAccountIds.length === 0) {
        await loadSelection();
      }
    };

    initialize();
  }, [refreshAccounts, loadSelection]);

  // Default select all asset accounts if nothing is selected
  useEffect(() => {
    if (accounts.length > 0 && selectedAccountIds.length === 0 && !loading) {
      const assetAccountIds = accounts
        .filter(acc => acc.account_type === AccountType.Asset)
        .map(acc => acc.id);

      if (assetAccountIds.length > 0) {
        console.log('Default selecting all asset accounts');
        setSelectedAccountIds(assetAccountIds);
      }
    }
  }, [accounts, selectedAccountIds, loading, setSelectedAccountIds]);

  // Validate selected accounts against available accounts
  useEffect(() => {
    if (accounts.length > 0 && selectedAccountIds.length > 0) {
      const availableIds = new Set(accounts.map(acc => acc.id));
      const validIds = selectedAccountIds.filter(id => availableIds.has(id));

      if (validIds.length !== selectedAccountIds.length) {
        console.warn('Some selected accounts are no longer available, updating selection');
        setSelectedAccountIds(validIds);
      }
    }
  }, [accounts, selectedAccountIds, setSelectedAccountIds]);

  return {
    accounts,
    selectedAccountIds,
    loading,
    error,
    setSelectedAccountIds,
    refreshAccounts,
    saveSelection,
    loadSelection,
  };
};
