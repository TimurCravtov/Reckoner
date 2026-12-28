// What only the Android app can do, added to the page by MainActivity.kt.
interface Bridge {
  hasAccess(): boolean
  askAccess(): void
  /** Answers with what went wrong, or an empty string. */
  open(path: string): string
}

export const android = (window as unknown as { ReckonerFiles?: Bridge }).ReckonerFiles
