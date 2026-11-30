/**
 * Lab 19-01 — Intl formatting
 */

/** Format number as currency for locale (e.g. en-US USD → $1,234.50) */
export function formatMoney(amount: number, locale: string, currency: string): string {
  return new Intl.NumberFormat(locale, { style: 'currency', currency }).format(amount)
}

/** Format ISO date string (YYYY-MM-DD) as locale date (timeZone UTC) */
export function formatDateUTC(isoDate: string, locale: string): string {
  // Parse as UTC midnight so SSR/client calendars agree; short month → "Jan".
  const d = new Date(`${isoDate}T00:00:00Z`)
  return new Intl.DateTimeFormat(locale, {
    timeZone: 'UTC',
    month: 'short',
    day: 'numeric',
    year: 'numeric'
  }).format(d)
}

/**
 * Relative time from `from` to `to` in seconds granularity when |diff| < 60,
 * else minutes if < 3600, else hours if < 86400, else days.
 * Use Intl.RelativeTimeFormat locale, numeric: 'auto'.
 */
export function formatRelative(from: Date, to: Date, locale: string): string {
  const diffSec = Math.round((to.getTime() - from.getTime()) / 1000)
  const rtf = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' })
  const abs = Math.abs(diffSec)
  if (abs < 60) return rtf.format(diffSec, 'second')
  if (abs < 3600) return rtf.format(Math.round(diffSec / 60), 'minute')
  if (abs < 86400) return rtf.format(Math.round(diffSec / 3600), 'hour')
  return rtf.format(Math.round(diffSec / 86400), 'day')
}
