import { useEffect, useRef, useState, useCallback } from 'react';

interface PerformanceMetrics {
  renderTime: number;
  memoryUsage?: number;
  componentMounts: number;
  rerenders: number;
}

interface UsePerformanceOptions {
  trackMemory?: boolean;
  logToConsole?: boolean;
  componentName?: string;
}

export const usePerformance = (options: UsePerformanceOptions = {}) => {
  const {
    trackMemory = false,
    logToConsole = import.meta.env.DEV,
    componentName = 'Component',
  } = options;

  const [metrics, setMetrics] = useState<PerformanceMetrics>({
    renderTime: 0,
    componentMounts: 0,
    rerenders: 0,
  });

  const renderStartTime = useRef<number>(0);
  const mountCount = useRef<number>(0);
  const rerenderCount = useRef<number>(0);

  // Track component mount
  useEffect(() => {
    mountCount.current += 1;
    if (logToConsole) {
      console.log(`${componentName} mounted (${mountCount.current} times)`);
    }
  }, [componentName, logToConsole]);

  // Track renders
  useEffect(() => {
    const endTime = performance.now();
    const renderTime = endTime - renderStartTime.current;
    
    rerenderCount.current += 1;
    
    const newMetrics: PerformanceMetrics = {
      renderTime,
      componentMounts: mountCount.current,
      rerenders: rerenderCount.current,
    };

    if (trackMemory && 'memory' in performance) {
      const memInfo = (performance as any).memory;
      newMetrics.memoryUsage = memInfo.usedJSHeapSize;
    }

    setMetrics(newMetrics);

    if (logToConsole) {
      console.log(`${componentName} render #${rerenderCount.current}:`, {
        renderTime: `${renderTime.toFixed(2)}ms`,
        memoryUsage: newMetrics.memoryUsage ? `${(newMetrics.memoryUsage / 1024 / 1024).toFixed(2)}MB` : 'N/A',
      });
    }
  });

  // Start timing before render
  renderStartTime.current = performance.now();

  const logMetrics = useCallback(() => {
    console.table({
      Component: componentName,
      'Render Time (ms)': metrics.renderTime.toFixed(2),
      'Memory Usage (MB)': metrics.memoryUsage ? (metrics.memoryUsage / 1024 / 1024).toFixed(2) : 'N/A',
      'Component Mounts': metrics.componentMounts,
      'Total Rerenders': metrics.rerenders,
    });
  }, [componentName, metrics]);

  return {
    metrics,
    logMetrics,
  };
};

// Hook for measuring async operations
export const useAsyncPerformance = () => {
  const [operations, setOperations] = useState<Record<string, number>>({});

  const measureAsync = useCallback(async <T>(
    operationName: string,
    asyncOperation: () => Promise<T>
  ): Promise<T> => {
    const startTime = performance.now();
    
    try {
      const result = await asyncOperation();
      const endTime = performance.now();
      const duration = endTime - startTime;
      
      setOperations(prev => ({
        ...prev,
        [operationName]: duration,
      }));

      if (import.meta.env.DEV) {
        console.log(`${operationName} completed in ${duration.toFixed(2)}ms`);
      }

      return result;
    } catch (error) {
      const endTime = performance.now();
      const duration = endTime - startTime;
      
      if (import.meta.env.DEV) {
        console.error(`${operationName} failed after ${duration.toFixed(2)}ms:`, error);
      }
      
      throw error;
    }
  }, []);

  const getOperationTime = useCallback((operationName: string): number | undefined => {
    return operations[operationName];
  }, [operations]);

  const getAllOperations = useCallback(() => {
    return { ...operations };
  }, [operations]);

  return {
    measureAsync,
    getOperationTime,
    getAllOperations,
  };
};

// Hook for tracking page load performance
export const usePagePerformance = (pageName: string) => {
  const [pageMetrics, setPageMetrics] = useState<{
    loadTime: number;
    domContentLoaded: number;
    firstContentfulPaint?: number;
    largestContentfulPaint?: number;
  } | null>(null);

  useEffect(() => {
    const measurePagePerformance = () => {
      const navigation = performance.getEntriesByType('navigation')[0] as PerformanceNavigationTiming;
      
      if (!navigation) return;
      
      const metrics = {
        loadTime: navigation.loadEventEnd - navigation.loadEventStart,
          domContentLoaded: navigation.domContentLoadedEventEnd - navigation.domContentLoadedEventStart,
        };

        // Try to get paint metrics
        const paintEntries = performance.getEntriesByType('paint');
        const fcp = paintEntries.find(entry => entry.name === 'first-contentful-paint');
        const lcp = performance.getEntriesByType('largest-contentful-paint')[0];

        if (fcp) {
          (metrics as any).firstContentfulPaint = fcp.startTime;
        }

        if (lcp) {
          (metrics as any).largestContentfulPaint = lcp.startTime;
        }

        setPageMetrics(metrics);

        if (import.meta.env.DEV) {
          console.log(`${pageName} performance:`, metrics);
        }
    };

    // Measure after page load
    if (document.readyState === 'complete') {
      measurePagePerformance();
      return; // No cleanup needed
    } else {
      window.addEventListener('load', measurePagePerformance);
      return () => window.removeEventListener('load', measurePagePerformance);
    }
  }, [pageName]);

  return pageMetrics;
};