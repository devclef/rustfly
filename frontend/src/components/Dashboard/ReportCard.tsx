import React from 'react';
import { ReportType } from '@/types';
import LoadingSpinner from '@/components/Layout/LoadingSpinner';

interface ReportCardProps {
  title: string;
  reportType: ReportType;
  icon: string;
  description: string;
  isActive?: boolean;
  isLoading?: boolean;
  onClick: () => void;
  children?: React.ReactNode;
}

const ReportCard: React.FC<ReportCardProps> = ({
  title,
  icon,
  description,
  isActive = false,
  isLoading = false,
  onClick,
  children,
}) => {
  return (
    <div
      onClick={onClick}
      className={`
        bg-white rounded-lg shadow-md p-6 cursor-pointer transition-all duration-200
        hover:shadow-lg hover:scale-105
        ${isActive ? 'ring-2 ring-blue-500 shadow-lg' : ''}
      `}
    >
      <div className="flex items-start justify-between mb-4">
        <div className="flex items-center space-x-3">
          <div className={`
            w-12 h-12 rounded-lg flex items-center justify-center text-2xl
            ${isActive ? 'bg-blue-100' : 'bg-gray-100'}
          `}>
            {icon}
          </div>
          <div>
            <h3 className="text-lg font-semibold text-gray-900">{title}</h3>
            <p className="text-sm text-gray-500">{description}</p>
          </div>
        </div>
        {isLoading && <LoadingSpinner size="sm" />}
      </div>
      
      {children && (
        <div className="mt-4 pt-4 border-t border-gray-200">
          {children}
        </div>
      )}
    </div>
  );
};

export default ReportCard;