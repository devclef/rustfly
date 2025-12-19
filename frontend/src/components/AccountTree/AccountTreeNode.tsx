import { Account } from '@/types';

interface AccountTreeNodeProps {
  account: Account;
  isSelected: boolean;
  onToggle: (accountId: number) => void;
}

const AccountTreeNode = ({ account, isSelected, onToggle }: AccountTreeNodeProps) => {
  const handleToggle = () => {
    onToggle(account.id);
  };

  const formatBalance = (balance: number, currencyCode: string): string => {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: currencyCode,
      minimumFractionDigits: 2,
    }).format(balance);
  };

  const getBalanceColor = (balance: number): string => {
    if (balance > 0) return 'text-green-600';
    if (balance < 0) return 'text-red-600';
    return 'text-gray-600';
  };

  return (
    <div
      className={`px-4 py-3 border-b border-gray-100 last:border-b-0 hover:bg-gray-50 transition-colors ${
        isSelected ? 'bg-blue-50' : ''
      }`}
    >
      <div className="flex items-center justify-between">
        <div className="flex items-center space-x-3 flex-1 min-w-0">
          <input
            type="checkbox"
            checked={isSelected}
            onChange={handleToggle}
            className="h-4 w-4 text-blue-600 focus:ring-blue-500 border-gray-300 rounded"
          />
          <div className="flex-1 min-w-0">
            <div className="flex items-center space-x-2">
              <p className="text-sm font-medium text-gray-900 truncate">
                {account.name}
              </p>
              {!account.include_net_worth && (
                <span className="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium bg-gray-100 text-gray-800">
                  Excluded from Net Worth
                </span>
              )}
            </div>
            <p className="text-xs text-gray-500 mt-1">
              ID: {account.id} • Type: {account.account_type}
            </p>
          </div>
        </div>
        <div className="text-right">
          <p className={`text-sm font-medium ${getBalanceColor(account.current_balance)}`}>
            {formatBalance(account.current_balance, account.currency_code)}
          </p>
          <p className="text-xs text-gray-500">{account.currency_code}</p>
        </div>
      </div>
    </div>
  );
};

export default AccountTreeNode;