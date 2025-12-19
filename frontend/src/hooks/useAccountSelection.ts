import { useState, useEffect, useCallback } from 'react';
import { Account } from '@/types';
import { accountsApi, configApi } from '@/services/endpoints';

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

const STORAGE_KEY = 'firefly-reporting-selected-accounts';

export const useAccountSelection = (): UseAccountSelectionReturn => {
  const [accounts, setAccounts] = useState<Account[]>([]);
  const [selectedAccountIds, setSelectedAccountIds] = useState<number[]>([]);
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
  }, []);

  // Load selection from local storage
  const loadSelectionFromStorage = useCallback(() => {
    try {
      const stored = localStorage.getItem(STORAGE_KEY);
      if (stored) {
        const parsedIds = JSON.parse(stored);
        if (Array.isArray(parsedIds)) {
          setSelectedAccountIds(parsedIds);
        }
      }
    } catch (err) {
      console.warn('Failed to load account selection from storage:', err);
    }
  }, []);

  // Save selection to local storage
  const saveSelectionToStorage = useCallback((ids: number[]) => {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(ids));
    } catch (err) {
      console.warn('Failed to save account selection to storage:', err);
    }
  }, []);

  // Load selection from server configuration
  const loadSelection = useCallback(async () => {
    try {
      const response = await configApi.getConfig();
      if (response.success && response.data.selectedAccounts) {
        setSelectedAccountIds(response.data.selectedAccounts);
        // Also save to local storage as backup
        saveSelectionToStorage(response.data.selectedAccounts);
      }
    } catch (err) {
      console.warn('Failed to load selection from server, using local storage');
      loadSelectionFromStorage();
    }
  }, [loadSelectionFromStorage, saveSelectionToStorage]);

  // Save selection to server configuration
  const saveSelection = useCallback(async () => {
    try {
      await configApi.updateConfig({
        selectedAccounts: selectedAccountIds,
      });
      // Also save to local storage as backup
      saveSelectionToStorage(selectedAccountIds);
    } catch (err) {
      console.warn('Failed to save selection to server, saved to local storage only');
      saveSelectionToStorage(selectedAccountIds);
      throw err;
    }
  }, [selectedAccountIds, saveSelectionToStorage]);

  // Update selected account IDs with automatic local storage save
  const updateSelectedAccountIds = useCallback((ids: number[]) => {
    setSelectedAccountIds(ids);
    saveSelectionToStorage(ids);
  }, [saveSelectionToStorage]);

  // Initial load
  useEffect(() => {
    const initialize = async () => {
      await refreshAccounts();
      await loadSelection();
    };
    
    initialize();
  }, [refreshAccounts, loadSelection]);

  // Validate selected accounts against available accounts
  useEffect(() => {
    if (accounts.length > 0 && selectedAccountIds.length > 0) {
      const availableIds = new Set(accounts.map(acc => acc.id));
      const validIds = selectedAccountIds.filter(id => availableIds.has(id));
      
      if (validIds.length !== selectedAccountIds.length) {
        console.warn('Some selected accounts are no longer available, updating selection');
        updateSelectedAccountIds(validIds);
      }
    }
  }, [accounts, selectedAccountIds, updateSelectedAccountIds]);

  return {
    accounts,
    selectedAccountIds,
    loading,
    error,
    setSelectedAccountIds: updateSelectedAccountIds,
    refreshAccounts,
    saveSelection,
    loadSelection,
  };
};