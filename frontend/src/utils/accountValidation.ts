import { Account, AccountType } from '@/types';

export interface ValidationResult {
  isValid: boolean;
  errors: string[];
  warnings: string[];
  suggestions: string[];
}

export interface SelectionValidationOptions {
  requireMinimumAccounts?: number;
  requireAssets?: boolean;
  allowEmptySelection?: boolean;
  checkBalanceConsistency?: boolean;
}

/**
 * Validates account selection for reporting purposes
 */
export const validateAccountSelection = (
  accounts: Account[],
  selectedAccountIds: number[],
  options: SelectionValidationOptions = {}
): ValidationResult => {
  const {
    requireMinimumAccounts = 1,
    requireAssets = true,
    allowEmptySelection = false,
    checkBalanceConsistency = true,
  } = options;

  const result: ValidationResult = {
    isValid: true,
    errors: [],
    warnings: [],
    suggestions: [],
  };

  // Get selected accounts
  const selectedAccounts = accounts.filter((acc) => selectedAccountIds.includes(acc.id));

  // Check for empty selection
  if (selectedAccounts.length === 0) {
    if (!allowEmptySelection) {
      result.isValid = false;
      result.errors.push('At least one account must be selected');
    }
    return result;
  }

  // Check minimum account requirement
  if (selectedAccounts.length < requireMinimumAccounts) {
    result.isValid = false;
    result.errors.push(
      `At least ${requireMinimumAccounts} account${
        requireMinimumAccounts > 1 ? 's' : ''
      } must be selected`
    );
  }

  // Group accounts by type
  const accountsByType = selectedAccounts.reduce((acc, account) => {
    acc[account.account_type] = acc[account.account_type] || [];
    acc[account.account_type].push(account);
    return acc;
  }, {} as Record<AccountType, Account[]>);

  // Check for required asset accounts
  if (requireAssets && !accountsByType[AccountType.Asset]?.length) {
    result.isValid = false;
    result.errors.push('At least one asset account must be selected for meaningful reports');
  }

  // Check for balance consistency
  if (checkBalanceConsistency) {
    const currencies = new Set(selectedAccounts.map((acc) => acc.currency_code));
    if (currencies.size > 3) {
      result.warnings.push(
        `Selection includes ${currencies.size} different currencies, which may affect report accuracy`
      );
    }

    // Check for accounts with zero balances
    const zeroBalanceAccounts = selectedAccounts.filter((acc) => acc.current_balance === 0);
    if (zeroBalanceAccounts.length > selectedAccounts.length * 0.5) {
      result.warnings.push(
        `${zeroBalanceAccounts.length} selected accounts have zero balance`
      );
    }
  }

  // Check for net worth calculation relevance
  const netWorthExcluded = selectedAccounts.filter((acc) => !acc.include_net_worth);
  if (netWorthExcluded.length > 0) {
    result.warnings.push(
      `${netWorthExcluded.length} selected accounts are excluded from net worth calculations`
    );
  }

  // Provide suggestions based on selection
  if (!accountsByType[AccountType.Liability]?.length && accountsByType[AccountType.Asset]?.length) {
    result.suggestions.push(
      'Consider including liability accounts for a complete financial picture'
    );
  }

  if (selectedAccounts.length === accounts.length) {
    result.suggestions.push(
      'All accounts are selected. Consider filtering to focus on specific account types'
    );
  }

  if (selectedAccounts.length < accounts.length * 0.1) {
    result.suggestions.push(
      'Very few accounts selected. Ensure you have included all relevant accounts'
    );
  }

  return result;
};

/**
 * Validates individual account for selection
 */
export const validateAccount = (account: Account): ValidationResult => {
  const result: ValidationResult = {
    isValid: true,
    errors: [],
    warnings: [],
    suggestions: [],
  };

  // Check for required fields
  if (!account.name || account.name.trim() === '') {
    result.isValid = false;
    result.errors.push('Account name is required');
  }

  if (!account.currency_code || account.currency_code.trim() === '') {
    result.isValid = false;
    result.errors.push('Account currency is required');
  }

  // Check for suspicious values
  if (account.current_balance < -1000000) {
    result.warnings.push('Account has a very large negative balance');
  }

  if (account.current_balance > 10000000) {
    result.warnings.push('Account has a very large positive balance');
  }

  return result;
};

/**
 * Suggests optimal account selection based on account types and balances
 */
export const suggestAccountSelection = (accounts: Account[]): number[] => {
  const suggestions: number[] = [];

  // Always include asset accounts with positive balances
  const assets = accounts.filter(
    (acc) => acc.account_type === AccountType.Asset && acc.current_balance > 0
  );
  suggestions.push(...assets.map((acc) => acc.id));

  // Include liability accounts with significant balances
  const liabilities = accounts.filter(
    (acc) => acc.account_type === AccountType.Liability && Math.abs(acc.current_balance) > 100
  );
  suggestions.push(...liabilities.map((acc) => acc.id));

  // Include accounts that are marked for net worth calculation
  const netWorthAccounts = accounts.filter(
    (acc) => acc.include_net_worth && !suggestions.includes(acc.id)
  );
  suggestions.push(...netWorthAccounts.map((acc) => acc.id));

  return suggestions;
};

/**
 * Formats validation result for display
 */
export const formatValidationMessage = (result: ValidationResult): string => {
  const messages: string[] = [];

  if (result.errors.length > 0) {
    messages.push(`Errors: ${result.errors.join(', ')}`);
  }

  if (result.warnings.length > 0) {
    messages.push(`Warnings: ${result.warnings.join(', ')}`);
  }

  if (result.suggestions.length > 0) {
    messages.push(`Suggestions: ${result.suggestions.join(', ')}`);
  }

  return messages.join(' | ') || 'Selection is valid';
};