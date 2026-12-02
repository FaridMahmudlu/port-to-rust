import { format, parsePrice, type Price } from './price.ts';

export function total(lines: string[]): string {
  const prices: Price[] = lines.map((l) => parsePrice(l));
  const sum = prices.reduce((acc, p) => acc + p.amount, 0); // float summation order matters
  return format({ amount: sum, currency: 'USD' });
}

export function sortLabels(labels: string[]): string[] {
  return [...labels].sort(); // UTF-16 code-unit order
}
