import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { AppState, Account, DateRange, LoadingState } from '@/types';

interface AppStore extends AppState {
  // Actions
  setAccounts: (accounts: Account[]) => void;
  setSelectedAccounts: (accountIds: number[]) => void;
  toggleAccountSelection: (accountId: number) => void;
  setDateRange: (dateRange: DateRange) => void;
  setBaseCurrency: (currency: string) => void;
  setLoading: (loading: LoadingState) => void;
  clearError: () => void;
  
  // Computed values
  getSelectedAccounts: () => Account[];
  isAccountSelected: (accountId: number) => boolean;
}

// Default date range (last 30 days)
const getDefaultDateRange = (): DateRange => {
  const end = new Date();
  const start = new Date();
  start.setDate(start.getDate() - 30);
  
  const startStr = start.toISOString().split('T')[0];
  const endStr = end.toISOString().split('T')[0];
  
  return {
    start: startStr || '',
    end: endStr || '',
  };
};

export const useAppState = create<AppStore>()(
  persist(
    (set, get) => ({
      // Initial state
      accounts: [],
      selectedAccounts: [],
      dateRange: getDefaultDateRange(),
      baseCurrency: 'USD',
      loading: {
        isLoading: false,
        error: undefined,
      },

      // Actions
      setAccounts: (accounts) => set({ accounts }),
      
      setSelectedAccounts: (accountIds) => set({ selectedAccounts: accountIds }),
      
      toggleAccountSelection: (accountId) => set((state) => ({
        selectedAccounts: state.selectedAccounts.includes(accountId)
          ? state.selectedAccounts.filter(id => id !== accountId)
          : [...state.selectedAccounts, accountId],
      })),
      
      setDateRange: (dateRange) => set({ dateRange }),
      
      setBaseCurrency: (currency) => set({ baseCurrency: currency }),
      
      setLoading: (loading) => set({ loading }),
      
      clearError: () => set((state) => ({
        loading: { ...state.loading, error: undefined },
      })),

      // Computed values
      getSelectedAccounts: () => {
        const { accounts, selectedAccounts } = get();
        return accounts.filter(account => selectedAccounts.includes(account.id));
      },
      
      isAccountSelected: (accountId) => {
        const { selectedAccounts } = get();
        return selectedAccounts.includes(accountId);
      },
    }),
    {
      name: 'firefly-reporting-app-state',
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        selectedAccounts: state.selectedAccounts,
        dateRange: state.dateRange,
        baseCurrency: state.baseCurrency,
      }),
    }
  )
);