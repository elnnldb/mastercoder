/**
 * Lab 19-01 — Intl formatting
 */

/** Format number as currency for locale (e.g. en-US USD → $1,234.50) */
export function formatMoney(amount: number, locale: string, currency: string): string {
  // TODO: Intl.NumberFormat
  throw new Error('TODO: formatMoney')
}

/** Format ISO date string (YYYY-MM-DD) as locale date (timeZone UTC) */
export function formatDateUTC(isoDate: string, locale: string): string {
  // TODO: Intl.DateTimeFormat with timeZone: 'UTC'
  throw new Error('TODO: formatDateUTC')
}

/**
 * Relative time from `from` to `to` in seconds granularity when |diff| < 60,
 * else minutes if < 3600, else hours if < 86400, else days.
 * Use Intl.RelativeTimeFormat locale, numeric: 'auto'.
 */
export function formatRelative(from: Date, to: Date, locale: string): string {
  // TODO
  throw new Error('TODO: formatRelative')
}
