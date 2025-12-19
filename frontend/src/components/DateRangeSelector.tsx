import React from 'react';
import { DateRange } from '@/types';

interface DateRangeSelectorProps {
  dateRange: DateRange;
  onChange: (dateRange: DateRange) => void;
  className?: string;
}

const DateRangeSelector: React.FC<DateRangeSelectorProps> = ({
  dateRange,
  onChange,
  className = '',
}) => {
  const handlePresetChange = (preset: string) => {
    const end = new Date();
    const start = new Date();

    switch (preset) {
      case 'last7days':
        start.setDate(start.getDate() - 7);
        break;
      case 'last30days':
        start.setDate(start.getDate() - 30);
        break;
      case 'last90days':
        start.setDate(start.getDate() - 90);
        break;
      case 'last6months':
        start.setMonth(start.getMonth() - 6);
        break;
      case 'lastyear':
        start.setFullYear(start.getFullYear() - 1);
        break;
      case 'thisyear':
        start.setMonth(0, 1);
        break;
      case 'custom':
        return; // Don't change dates for custom option
      default:
        start.setDate(start.getDate() - 30);
    }

    const startStr = start.toISOString().split('T')[0];
    const endStr = end.toISOString().split('T')[0];
    
    if (startStr && endStr) {
      onChange({
        start: startStr,
        end: endStr,
      });
    }
  };

  const handleStartDateChange = (value: string) => {
    onChange({
      ...dateRange,
      start: value,
    });
  };

  const handleEndDateChange = (value: string) => {
    onChange({
      ...dateRange,
      end: value,
    });
  };

  const getCurrentPreset = (): string => {
    const today = new Date();
    const startDate = new Date(dateRange.start);
    const endDate = new Date(dateRange.end);
    
    // Check if end date is today (within 1 day)
    const isEndToday = Math.abs(endDate.getTime() - today.getTime()) < 24 * 60 * 60 * 1000;
    
    if (!isEndToday) return 'custom';
    
    const daysDiff = Math.floor((today.getTime() - startDate.getTime()) / (24 * 60 * 60 * 1000));
    
    if (daysDiff === 7) return 'last7days';
    if (daysDiff === 30) return 'last30days';
    if (daysDiff === 90) return 'last90days';
    if (daysDiff >= 180 && daysDiff <= 186) return 'last6months';
    if (daysDiff >= 365 && daysDiff <= 370) return 'lastyear';
    
    // Check if it's this year
    const thisYearStart = new Date(today.getFullYear(), 0, 1);
    if (Math.abs(startDate.getTime() - thisYearStart.getTime()) < 24 * 60 * 60 * 1000) {
      return 'thisyear';
    }
    
    return 'custom';
  };

  return (
    <div className={`space-y-4 ${className}`}>
      <div>
        <label htmlFor="date-preset" className="block text-sm font-medium text-gray-700 mb-2">
          Time Period
        </label>
        <select
          id="date-preset"
          value={getCurrentPreset()}
          onChange={(e) => handlePresetChange(e.target.value)}
          className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
        >
          <option value="last7days">Last 7 days</option>
          <option value="last30days">Last 30 days</option>
          <option value="last90days">Last 90 days</option>
          <option value="last6months">Last 6 months</option>
          <option value="lastyear">Last year</option>
          <option value="thisyear">This year</option>
          <option value="custom">Custom range</option>
        </select>
      </div>

      {getCurrentPreset() === 'custom' && (
        <div className="grid grid-cols-2 gap-4">
          <div>
            <label htmlFor="start-date" className="block text-sm font-medium text-gray-700 mb-1">
              Start Date
            </label>
            <input
              type="date"
              id="start-date"
              value={dateRange.start}
              onChange={(e) => handleStartDateChange(e.target.value)}
              className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            />
          </div>
          <div>
            <label htmlFor="end-date" className="block text-sm font-medium text-gray-700 mb-1">
              End Date
            </label>
            <input
              type="date"
              id="end-date"
              value={dateRange.end}
              onChange={(e) => handleEndDateChange(e.target.value)}
              className="block w-full border border-gray-300 rounded-md px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
            />
          </div>
        </div>
      )}
    </div>
  );
};

export default DateRangeSelector;