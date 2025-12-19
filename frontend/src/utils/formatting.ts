// Format currency values
export const formatCurrency = (
  amount: number,
  currency: string = 'USD',
  locale: string = 'en-US'
): string => {
  return new Intl.NumberFormat(locale, {
    style: 'currency',
    currency: currency,
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(amount);
};

// Format large numbers with abbreviations (K, M, B)
export const formatLargeNumber = (
  num: number,
  currency?: string,
  locale: string = 'en-US'
): string => {
  const absNum = Math.abs(num);
  const sign = num < 0 ? '-' : '';
  
  if (absNum >= 1e9) {
    const formatted = (absNum / 1e9).toFixed(1);
    return currency 
      ? `${sign}${formatCurrency(parseFloat(formatted), currency, locale).replace(/\d+\.\d+/, formatted)}B`
      : `${sign}${formatted}B`;
  }
  
  if (absNum >= 1e6) {
    const formatted = (absNum / 1e6).toFixed(1);
    return currency 
      ? `${sign}${formatCurrency(parseFloat(formatted), currency, locale).replace(/\d+\.\d+/, formatted)}M`
      : `${sign}${formatted}M`;
  }
  
  if (absNum >= 1e3) {
    const formatted = (absNum / 1e3).toFixed(1);
    return currency 
      ? `${sign}${formatCurrency(parseFloat(formatted), currency, locale).replace(/\d+\.\d+/, formatted)}K`
      : `${sign}${formatted}K`;
  }
  
  return currency ? formatCurrency(num, currency, locale) : num.toFixed(2);
};

// Format dates
export const formatDate = (
  date: string | Date,
  options: Intl.DateTimeFormatOptions = {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  },
  locale: string = 'en-US'
): string => {
  const dateObj = typeof date === 'string' ? new Date(date) : date;
  return new Intl.DateTimeFormat(locale, options).format(dateObj);
};

// Format relative time (e.g., "2 days ago")
export const formatRelativeTime = (
  date: string | Date,
  locale: string = 'en-US'
): string => {
  const dateObj = typeof date === 'string' ? new Date(date) : date;
  const now = new Date();
  const diffInSeconds = Math.floor((now.getTime() - dateObj.getTime()) / 1000);
  
  const rtf = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' });
  
  if (diffInSeconds < 60) {
    return rtf.format(-diffInSeconds, 'second');
  }
  
  const diffInMinutes = Math.floor(diffInSeconds / 60);
  if (diffInMinutes < 60) {
    return rtf.format(-diffInMinutes, 'minute');
  }
  
  const diffInHours = Math.floor(diffInMinutes / 60);
  if (diffInHours < 24) {
    return rtf.format(-diffInHours, 'hour');
  }
  
  const diffInDays = Math.floor(diffInHours / 24);
  if (diffInDays < 30) {
    return rtf.format(-diffInDays, 'day');
  }
  
  const diffInMonths = Math.floor(diffInDays / 30);
  if (diffInMonths < 12) {
    return rtf.format(-diffInMonths, 'month');
  }
  
  const diffInYears = Math.floor(diffInMonths / 12);
  return rtf.format(-diffInYears, 'year');
};

// Format percentage
export const formatPercentage = (
  value: number,
  decimals: number = 1,
  locale: string = 'en-US'
): string => {
  return new Intl.NumberFormat(locale, {
    style: 'percent',
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  }).format(value / 100);
};