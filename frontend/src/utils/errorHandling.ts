import { ErrorResponse } from '@/types';

// Enhanced error severity levels
export enum ErrorSeverity {
  INFO = 'info',
  WARNING = 'warning',
  ERROR = 'error',
  CRITICAL = 'critical'
}

// Error categories for better handling
export enum ErrorCategory {
  VALIDATION = 'validation',
  AUTHENTICATION = 'authentication',
  AUTHORIZATION = 'authorization',
  NETWORK = 'network',
  SERVER = 'server',
  RATE_LIMIT = 'rate_limit',
  SERVICE_UNAVAILABLE = 'service_unavailable',
  TIMEOUT = 'timeout',
  UNKNOWN = 'unknown'
}

// Enhanced error display interface
export interface ErrorDisplay {
  message: string;
  suggestions: string[];
  canRetry: boolean;
  isNetworkIssue: boolean;
  severity: ErrorSeverity;
  category: ErrorCategory;
  correlationId?: string;
  retryAfter?: number;
  field?: string;
}

// Format error message for display to users
export const formatErrorMessage = (error: ErrorResponse | string): string => {
  if (typeof error === 'string') {
    return error;
  }

  return error.message || 'An unexpected error occurred';
};

// Get suggested actions from error response
export const getErrorSuggestions = (error: ErrorResponse): string[] => {
  return error.suggested_actions || ['Please try again later'];
};

// Determine error category from error code
export const getErrorCategory = (errorCode: string): ErrorCategory => {
  switch (errorCode) {
    case 'VALIDATION_ERROR':
      return ErrorCategory.VALIDATION;
    case 'AUTHENTICATION_ERROR':
      return ErrorCategory.AUTHENTICATION;
    case 'AUTHORIZATION_ERROR':
      return ErrorCategory.AUTHORIZATION;
    case 'NETWORK_ERROR':
    case 'TIMEOUT_ERROR':
      return ErrorCategory.NETWORK;
    case 'RATE_LIMIT_ERROR':
      return ErrorCategory.RATE_LIMIT;
    case 'SERVICE_UNAVAILABLE':
      return ErrorCategory.SERVICE_UNAVAILABLE;
    case 'DATABASE_ERROR':
    case 'API_ERROR':
    case 'INTERNAL_ERROR':
      return ErrorCategory.SERVER;
    default:
      return ErrorCategory.UNKNOWN;
  }
};

// Determine error severity from error code
export const getErrorSeverity = (errorCode: string): ErrorSeverity => {
  switch (errorCode) {
    case 'VALIDATION_ERROR':
    case 'AUTHENTICATION_ERROR':
      return ErrorSeverity.WARNING;
    case 'AUTHORIZATION_ERROR':
    case 'RATE_LIMIT_ERROR':
      return ErrorSeverity.INFO;
    case 'NETWORK_ERROR':
    case 'TIMEOUT_ERROR':
    case 'SERVICE_UNAVAILABLE':
      return ErrorSeverity.ERROR;
    case 'DATABASE_ERROR':
    case 'INTERNAL_ERROR':
      return ErrorSeverity.CRITICAL;
    default:
      return ErrorSeverity.ERROR;
  }
};

// Check if error is a network error
export const isNetworkError = (error: ErrorResponse): boolean => {
  return getErrorCategory(error.error_code || '') === ErrorCategory.NETWORK;
};

// Check if error is a client error (4xx)
export const isClientError = (error: ErrorResponse): boolean => {
  const category = getErrorCategory(error.error_code || '');
  return category === ErrorCategory.VALIDATION || 
         category === ErrorCategory.AUTHENTICATION || 
         category === ErrorCategory.AUTHORIZATION;
};

// Check if error is a server error (5xx)
export const isServerError = (error: ErrorResponse): boolean => {
  const category = getErrorCategory(error.error_code || '');
  return category === ErrorCategory.SERVER;
};

// Check if error is retryable
export const isRetryableError = (error: ErrorResponse): boolean => {
  const category = getErrorCategory(error.error_code || '');
  return category === ErrorCategory.NETWORK || 
         category === ErrorCategory.SERVER || 
         category === ErrorCategory.SERVICE_UNAVAILABLE ||
         category === ErrorCategory.TIMEOUT;
};

// Get retry delay for rate limit errors
export const getRetryDelay = (error: ErrorResponse): number => {
  if (error.error_code === 'RATE_LIMIT_ERROR' && error.retry_after) {
    return error.retry_after * 1000; // Convert to milliseconds
  }
  
  // Default exponential backoff delays
  const category = getErrorCategory(error.error_code || '');
  switch (category) {
    case ErrorCategory.NETWORK:
      return 2000; // 2 seconds
    case ErrorCategory.SERVER:
      return 5000; // 5 seconds
    case ErrorCategory.SERVICE_UNAVAILABLE:
      return 10000; // 10 seconds
    case ErrorCategory.TIMEOUT:
      return 3000; // 3 seconds
    default:
      return 1000; // 1 second
  }
};

// Create a comprehensive error display object
export const createErrorDisplay = (error: ErrorResponse | string): ErrorDisplay => {
  if (typeof error === 'string') {
    return {
      message: error,
      suggestions: ['Please try again later'],
      canRetry: true,
      isNetworkIssue: false,
      severity: ErrorSeverity.ERROR,
      category: ErrorCategory.UNKNOWN,
    };
  }

  const category = getErrorCategory(error.error_code || '');
  const severity = getErrorSeverity(error.error_code || '');

  const result: ErrorDisplay = {
    message: formatErrorMessage(error),
    suggestions: getErrorSuggestions(error),
    canRetry: isRetryableError(error),
    isNetworkIssue: isNetworkError(error),
    severity,
    category,
  };

  if (error.correlation_id) {
    result.correlationId = error.correlation_id;
  }
  if (error.retry_after) {
    result.retryAfter = error.retry_after;
  }
  if (error.field) {
    result.field = error.field;
  }

  return result;
};

// Error logging utility
export const logError = (error: ErrorResponse | string, context?: string) => {
  const errorDisplay = createErrorDisplay(error);
  
  const logData = {
    message: errorDisplay.message,
    category: errorDisplay.category,
    severity: errorDisplay.severity,
    correlationId: errorDisplay.correlationId,
    context,
    timestamp: new Date().toISOString(),
  };

  // Log to console in development
  if (import.meta.env.DEV) {
    console.error('Frontend Error:', logData);
  }

  // In production, you might want to send this to an error tracking service
  // Example: sendToErrorTracking(logData);
};

// Error recovery strategies
export const getRecoveryStrategy = (error: ErrorResponse): string => {
  const category = getErrorCategory(error.error_code || '');
  
  switch (category) {
    case ErrorCategory.AUTHENTICATION:
      return 'redirect_to_login';
    case ErrorCategory.AUTHORIZATION:
      return 'show_access_denied';
    case ErrorCategory.RATE_LIMIT:
      return 'show_rate_limit_message';
    case ErrorCategory.SERVICE_UNAVAILABLE:
      return 'show_maintenance_message';
    case ErrorCategory.NETWORK:
      return 'show_offline_message';
    case ErrorCategory.VALIDATION:
      return 'highlight_invalid_fields';
    default:
      return 'show_generic_error';
  }
};

// Graceful degradation helper
export const shouldShowFallbackContent = (error: ErrorResponse): boolean => {
  const category = getErrorCategory(error.error_code || '');
  return category === ErrorCategory.SERVICE_UNAVAILABLE || 
         category === ErrorCategory.NETWORK ||
         category === ErrorCategory.TIMEOUT;
};