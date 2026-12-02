export type Currency = 'USD' | 'EUR';

export interface Price {
  amount: number;
  currency: Currency;
  note?: string;
}

// parseFloat is lenient: "12.5abc" -> 12.5, "" -> NaN
export function parsePrice(raw: string, currency: Currency = 'USD'): Price {
  const amount = parseFloat(raw.replace(',', '.'));
  if (Number.isNaN(amount)) {
    throw new Error(`invalid price: ${raw}`);
  }
  return { amount, currency };
}

// toFixed has its own rounding: (1.005).toFixed(2) === "1.00"
export function format(p: Price): string {
  return `${p.amount.toFixed(2)} ${p.currency}`;
}
