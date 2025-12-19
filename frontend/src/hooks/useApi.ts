import { useState, useEffect, useCallback } from 'react';
import { ErrorResponse, LoadingState } from '@/types';

// Generic hook for API calls with loading and error states
export const useApi = <T>(
  apiCall: () => Promise<T>,
  dependencies: unknown[] = []
) => {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState<LoadingState>({
    isLoading: false,
    error: undefined,
  });

  const execute = useCallback(async () => {
    try {
      setLoading({ isLoading: true, error: undefined });
      const result = await apiCall();
      setData(result);
    } catch (error) {
      const errorResponse = error as ErrorResponse;
      setLoading({
        isLoading: false,
        error: errorResponse.message || 'An unexpected error occurred',
      });
    } finally {
      setLoading(prev => ({ ...prev, isLoading: false }));
    }
  }, dependencies);

  useEffect(() => {
    execute();
  }, [execute]);

  const refetch = useCallback(() => {
    execute();
  }, [execute]);

  return {
    data,
    loading: loading.isLoading,
    error: loading.error,
    refetch,
  };
};

// Hook for manual API calls (doesn't execute automatically)
export const useApiCall = <T>() => {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState<LoadingState>({
    isLoading: false,
    error: undefined,
  });

  const execute = useCallback(async (apiCall: () => Promise<T>) => {
    try {
      setLoading({ isLoading: true, error: undefined });
      const result = await apiCall();
      setData(result);
      return result;
    } catch (error) {
      const errorResponse = error as ErrorResponse;
      const errorMessage = errorResponse.message || 'An unexpected error occurred';
      setLoading({
        isLoading: false,
        error: errorMessage,
      });
      throw error;
    } finally {
      setLoading(prev => ({ ...prev, isLoading: false }));
    }
  }, []);

  const reset = useCallback(() => {
    setData(null);
    setLoading({ isLoading: false, error: undefined });
  }, []);

  return {
    data,
    loading: loading.isLoading,
    error: loading.error,
    execute,
    reset,
  };
};

// Hook for debounced API calls (useful for search)
export const useDebouncedApi = <T>(
  apiCall: (query: string) => Promise<T>,
  delay: number = 300
) => {
  const [data, setData] = useState<T | null>(null);
  const [loading, setLoading] = useState<LoadingState>({
    isLoading: false,
    error: undefined,
  });
  const [query, setQuery] = useState<string>('');

  useEffect(() => {
    if (!query.trim()) {
      setData(null);
      return;
    }

    const timeoutId = setTimeout(async () => {
      try {
        setLoading({ isLoading: true, error: undefined });
        const result = await apiCall(query);
        setData(result);
      } catch (error) {
        const errorResponse = error as ErrorResponse;
        setLoading({
          isLoading: false,
          error: errorResponse.message || 'An unexpected error occurred',
        });
      } finally {
        setLoading(prev => ({ ...prev, isLoading: false }));
      }
    }, delay);

    return () => clearTimeout(timeoutId);
  }, [query, delay, apiCall]);

  return {
    data,
    loading: loading.isLoading,
    error: loading.error,
    setQuery,
    query,
  };
};