import React, { useState, useEffect, useCallback } from 'react';
import LoadingSpinner from '@/components/Layout/LoadingSpinner';

interface ProgressiveLoaderProps<T> {
  loadData: (page: number, pageSize: number) => Promise<{
    data: T[];
    hasMore: boolean;
    total?: number;
  }>;
  renderItems: (items: T[]) => React.ReactNode;
  renderEmpty?: () => React.ReactNode;
  renderError?: (error: string, retry: () => void) => React.ReactNode;
  pageSize?: number;
  loadingThreshold?: number;
  className?: string;
  autoLoad?: boolean;
}

function ProgressiveLoader<T>({
  loadData,
  renderItems,
  renderEmpty,
  renderError,
  pageSize = 20,
  loadingThreshold = 200,
  className = '',
  autoLoad = true,
}: ProgressiveLoaderProps<T>) {
  const [items, setItems] = useState<T[]>([]);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [hasMore, setHasMore] = useState(true);
  const [page, setPage] = useState(0);
  const [total, setTotal] = useState<number | undefined>();

  const loadMore = useCallback(async () => {
    if (loading || !hasMore) return;

    try {
      setLoading(true);
      setError(null);
      
      const result = await loadData(page, pageSize);
      
      setItems(prev => [...prev, ...result.data]);
      setHasMore(result.hasMore);
      setTotal(result.total);
      setPage(prev => prev + 1);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Failed to load data');
    } finally {
      setLoading(false);
    }
  }, [loadData, page, pageSize, loading, hasMore]);

  const retry = useCallback(() => {
    setError(null);
    loadMore();
  }, [loadMore]);

  // Reset function removed as it was unused

  // Initial load
  useEffect(() => {
    if (autoLoad && items.length === 0 && !loading && !error) {
      loadMore();
    }
  }, [autoLoad, items.length, loading, error, loadMore]);

  // Scroll-based loading
  useEffect(() => {
    if (!autoLoad) return;

    const handleScroll = () => {
      if (loading || !hasMore || error) return;

      const scrollHeight = document.documentElement.scrollHeight;
      const scrollTop = document.documentElement.scrollTop;
      const clientHeight = document.documentElement.clientHeight;

      if (scrollHeight - scrollTop - clientHeight < loadingThreshold) {
        loadMore();
      }
    };

    window.addEventListener('scroll', handleScroll);
    return () => window.removeEventListener('scroll', handleScroll);
  }, [loading, hasMore, error, loadMore, loadingThreshold, autoLoad]);

  if (error && items.length === 0) {
    return renderError ? (
      renderError(error, retry)
    ) : (
      <div className="text-center py-8">
        <p className="text-red-600 mb-4">{error}</p>
        <button
          onClick={retry}
          className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors"
        >
          Try Again
        </button>
      </div>
    );
  }

  if (items.length === 0 && !loading) {
    return renderEmpty ? (
      renderEmpty()
    ) : (
      <div className="text-center py-8 text-gray-500">
        <p>No data available</p>
      </div>
    );
  }

  return (
    <div className={className}>
      {renderItems(items)}
      
      {loading && (
        <div className="flex items-center justify-center py-4">
          <LoadingSpinner size="md" />
          <span className="ml-2 text-sm text-gray-500">Loading more...</span>
        </div>
      )}
      
      {error && items.length > 0 && (
        <div className="text-center py-4">
          <p className="text-red-600 text-sm mb-2">{error}</p>
          <button
            onClick={retry}
            className="px-3 py-1 text-sm bg-red-600 text-white rounded hover:bg-red-700 transition-colors"
          >
            Retry
          </button>
        </div>
      )}
      
      {!hasMore && items.length > 0 && (
        <div className="text-center py-4 text-sm text-gray-500">
          {total ? `Showing all ${total} items` : 'No more items to load'}
        </div>
      )}
      
      {!autoLoad && hasMore && !loading && (
        <div className="text-center py-4">
          <button
            onClick={loadMore}
            className="px-4 py-2 bg-blue-600 text-white rounded-md hover:bg-blue-700 transition-colors"
          >
            Load More
          </button>
        </div>
      )}
    </div>
  );
}

export default ProgressiveLoader;