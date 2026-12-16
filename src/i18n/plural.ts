// Pluralformen über Intl.PluralRules (Tschechisch, Polnisch, Bosnisch kennen
// mehr als zwei Formen). `#` im Text wird durch die Zahl ersetzt.
type Forms = Partial<Record<Intl.LDMLPluralRule, string>> & { other: string };

export function plural(locale: string, n: number, forms: Forms): string {
  const rule = new Intl.PluralRules(locale).select(n);
  return (forms[rule] ?? forms.other).replace("#", String(n));
}

/** Plural-Funktion für eine feste Sprache. */
export const pluralFor = (locale: string) => (n: number, forms: Forms) => plural(locale, n, forms);
