import React from 'react';

interface ProgressIndicatorProps {
  progress?: number; // 0-100
  message?: string;
  subMessage?: string;
  size?: 'sm' | 'md' | 'lg';
  variant?: 'spinner' | 'bar' | 'dots';
  className?: string;
}

const ProgressIndicator: React.FC<ProgressIndicatorProps> = ({
  progress,
  message,
  subMessage,
  size = 'md',
  variant = 'spinner',
  className = '',
}) => {
  const sizeClasses = {
    sm: 'h-4 w-4',
    md: 'h-8 w-8',
    lg: 'h-12 w-12',
  };

  const renderSpinner = () => (
    <div
      className={`animate-spin rounded-full border-2 border-gray-300 border-t-blue-600 ${sizeClasses[size]}`}
    />
  );

  const renderProgressBar = () => (
    <div className="w-full bg-gray-200 rounded-full h-2">
      <div
        className="bg-blue-600 h-2 rounded-full transition-all duration-300 ease-out"
        style={{ width: `${progress || 0}%` }}
      />
    </div>
  );

  const renderDots = () => (
    <div className="flex space-x-1">
      {[0, 1, 2].map((i) => (
        <div
          key={i}
          className={`bg-blue-600 rounded-full animate-pulse ${
            size === 'sm' ? 'w-2 h-2' : size === 'md' ? 'w-3 h-3' : 'w-4 h-4'
          }`}
          style={{
            animationDelay: `${i * 0.2}s`,
            animationDuration: '1s',
          }}
        />
      ))}
    </div>
  );

  const renderIndicator = () => {
    switch (variant) {
      case 'bar':
        return renderProgressBar();
      case 'dots':
        return renderDots();
      default:
        return renderSpinner();
    }
  };

  return (
    <div className={`flex flex-col items-center justify-center space-y-3 ${className}`}>
      {renderIndicator()}
      
      {message && (
        <div className="text-center">
          <p className={`font-medium text-gray-900 ${
            size === 'sm' ? 'text-sm' : size === 'md' ? 'text-base' : 'text-lg'
          }`}>
            {message}
          </p>
          {subMessage && (
            <p className={`text-gray-500 mt-1 ${
              size === 'sm' ? 'text-xs' : size === 'md' ? 'text-sm' : 'text-base'
            }`}>
              {subMessage}
            </p>
          )}
        </div>
      )}
      
      {variant === 'bar' && typeof progress === 'number' && (
        <p className="text-sm text-gray-500">
          {Math.round(progress)}% complete
        </p>
      )}
    </div>
  );
};

export default ProgressIndicator;