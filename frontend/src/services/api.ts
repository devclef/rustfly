import axios, { AxiosInstance, AxiosRequestConfig, AxiosResponse } from 'axios';
import { ApiResponse, ErrorResponse } from '@/types';

// Create axios instance with default configuration
const createApiClient = (): AxiosInstance => {
  const client = axios.create({
    baseURL: '/api',
    timeout: 30000,
    headers: {
      'Content-Type': 'application/json',
    },
  });

  // Request interceptor for adding auth tokens, logging, etc.
  client.interceptors.request.use(
    (config) => {
      // Add timestamp to prevent caching
      if (config.method === 'get') {
        config.params = {
          ...config.params,
          _t: Date.now(),
        };
      }

      // Log request in development
      if (import.meta.env.DEV) {
        console.log(`🚀 API Request: ${config.method?.toUpperCase()} ${config.url}`, {
          params: config.params,
          data: config.data,
        });
      }

      return config;
    },
    (error) => {
      console.error('Request interceptor error:', error);
      return Promise.reject(error);
    }
  );

  // Response interceptor for handling errors and transforming responses
  client.interceptors.response.use(
    (response: AxiosResponse) => {
      // Log response in development
      if (import.meta.env.DEV) {
        console.log(`✅ API Response: ${response.config.method?.toUpperCase()} ${response.config.url}`, {
          status: response.status,
          data: response.data,
        });
      }

      return response;
    },
    (error) => {
      // Log error in development
      if (import.meta.env.DEV) {
        console.error(`❌ API Error: ${error.config?.method?.toUpperCase()} ${error.config?.url}`, {
          status: error.response?.status,
          data: error.response?.data,
          message: error.message,
        });
      }

      // Transform error response to match our ErrorResponse type
      if (error.response?.data) {
        const errorData: ErrorResponse = {
          error_code: error.response.data.error_code || 'UNKNOWN_ERROR',
          message: error.response.data.message || error.message || 'An unexpected error occurred',
          details: error.response.data.details,
          suggested_actions: error.response.data.suggested_actions || ['Please try again later'],
          timestamp: error.response.data.timestamp || new Date().toISOString(),
        };
        
        return Promise.reject(errorData);
      }

      // Handle network errors
      if (error.code === 'ECONNABORTED') {
        const timeoutError: ErrorResponse = {
          error_code: 'TIMEOUT_ERROR',
          message: 'Request timed out. Please check your connection and try again.',
          suggested_actions: ['Check your internet connection', 'Try again in a few moments'],
          timestamp: new Date().toISOString(),
        };
        return Promise.reject(timeoutError);
      }

      // Handle network connectivity issues
      if (!error.response) {
        const networkError: ErrorResponse = {
          error_code: 'NETWORK_ERROR',
          message: 'Unable to connect to the server. Please check your connection.',
          suggested_actions: ['Check your internet connection', 'Verify the server is running'],
          timestamp: new Date().toISOString(),
        };
        return Promise.reject(networkError);
      }

      return Promise.reject(error);
    }
  );

  return client;
};

// Create the API client instance
export const apiClient = createApiClient();

// Generic API request wrapper with retry logic
export const apiRequest = async <T>(
  config: AxiosRequestConfig,
  retries: number = 2
): Promise<ApiResponse<T>> => {
  let lastError: ErrorResponse;

  for (let attempt = 0; attempt <= retries; attempt++) {
    try {
      const response = await apiClient.request<ApiResponse<T>>(config);
      return response.data;
    } catch (error) {
      lastError = error as ErrorResponse;

      // Don't retry on client errors (4xx) or the last attempt
      if (
        attempt === retries ||
        (lastError.error_code && lastError.error_code.startsWith('4'))
      ) {
        break;
      }

      // Exponential backoff delay
      const delay = Math.min(1000 * Math.pow(2, attempt), 5000);
      await new Promise(resolve => setTimeout(resolve, delay));
    }
  }

  throw lastError!;
};

// Utility function to handle API responses with loading states
export const withLoadingState = async <T>(
  apiCall: () => Promise<ApiResponse<T>>,
  setLoading: (loading: boolean) => void,
  setError: (error: string | null) => void
): Promise<T | null> => {
  try {
    setLoading(true);
    setError(null);
    
    const response = await apiCall();
    
    if (response.success) {
      return response.data;
    } else {
      setError(response.message || 'Request failed');
      return null;
    }
  } catch (error) {
    const errorResponse = error as ErrorResponse;
    setError(errorResponse.message);
    return null;
  } finally {
    setLoading(false);
  }
};