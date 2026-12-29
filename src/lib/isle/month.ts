// The days of a month as a calendar shows them. Nothing here knows about the page, so it can be tested on its own.

/** Six weeks, so that every month is as tall, from the one with the 1st. `first` is the day a week begins with: 0 is Sunday. */
export function daysOf(year: number, month: number, first: number): Date[] {
  const before = (new Date(year, month, 1).getDay() - first + 7) % 7
  return Array.from({ length: 42 }, (_, i) => new Date(year, month, 1 - before + i))
}

/** The day a week begins with where this language is spoken. */
export function weekStart(language: string): number {
  type Week = { firstDay: number }
  // It is a function now, and was a property before.
  const locale = new Intl.Locale(language) as Intl.Locale & { getWeekInfo?: () => Week; weekInfo?: Week }
  return ((locale.getWeekInfo?.() ?? locale.weekInfo)?.firstDay ?? 1) % 7
}

/** How many days later `to` is. A day may have 23 or 25 hours, so they are not counted by the clock. */
export function daysBetween(from: Date, to: Date): number {
  const [a, b] = [from, to].map((day) => Date.UTC(day.getFullYear(), day.getMonth(), day.getDate())) as [number, number]
  return Math.round((b - a) / 86_400_000)
}
