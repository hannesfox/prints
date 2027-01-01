// Materialkosten aus Gewicht und Filamentpreis.
import type { Settings } from "@/api/types";
import { numberLocale } from "@/i18n";

type Prices = Pick<Settings, "currency" | "filamentPricePerKg" | "filamentPrices">;

/** Preis je kg: eigener Preis nur bei genau einem Material, sonst der allgemeine. */
export function pricePerKg(filament: string, prices: Prices): number {
  const own = filament ? prices.filamentPrices[filament] : undefined;
  return own !== undefined && own > 0 ? own : prices.filamentPricePerKg;
}

/** `null`, wenn Gewicht oder Preis fehlen. */
export function materialCost(weightG: number, filament: string, prices: Prices | undefined): number | null {
  if (!prices || !Number.isFinite(weightG) || weightG <= 0) return null;
  const price = pricePerKg(filament, prices);
  return price > 0 ? (weightG / 1000) * price : null;
}

export function formatMoney(amount: number, currency: string): string {
  try {
    return amount.toLocaleString(numberLocale, { style: "currency", currency });
  } catch {
    return `${amount.toFixed(2)} ${currency}`;
  }
}
