import React, { useState, useEffect, useCallback } from 'react';

interface DebouncedInputProps extends Omit<React.InputHTMLAttributes<HTMLInputElement>, 'onChange'> {
  value: string;
  onChange: (value: string) => void;
  debounceMs?: number;
  onDebouncedChange?: (value: string) => void;
  showLoadingIndicator?: boolean;
  className?: string;
}

const DebouncedInput: React.FC<DebouncedInputProps> = ({
  value,
  onChange,
  debounceMs = 300,
  onDebouncedChange,
  showLoadingIndicator = false,
  className = '',
  ...inputProps
}) => {
  const [localValue, setLocalValue] = useState(value);
  const [isDebouncing, setIsDebouncing] = useState(false);

  // Update local value when prop value changes
  useEffect(() => {
    setLocalValue(value);
  }, [value]);

  // Debounced effect
  useEffect(() => {
    if (localValue === value) return;

    setIsDebouncing(true);
    const timeoutId = setTimeout(() => {
      onChange(localValue);
      onDebouncedChange?.(localValue);
      setIsDebouncing(false);
    }, debounceMs);

    return () => {
      clearTimeout(timeoutId);
      setIsDebouncing(false);
    };
  }, [localValue, value, onChange, onDebouncedChange, debounceMs]);

  const handleInputChange = useCallback((e: React.ChangeEvent<HTMLInputElement>) => {
    setLocalValue(e.target.value);
  }, []);

  return (
    <div className="relative">
      <input
        {...inputProps}
        value={localValue}
        onChange={handleInputChange}
        className={`${className} ${isDebouncing && showLoadingIndicator ? 'pr-8' : ''}`}
      />
      {isDebouncing && showLoadingIndicator && (
        <div className="absolute inset-y-0 right-0 pr-3 flex items-center pointer-events-none">
          <div className="w-4 h-4 border-2 border-gray-300 border-t-blue-600 rounded-full animate-spin" />
        </div>
      )}
    </div>
  );
};

export default DebouncedInput;