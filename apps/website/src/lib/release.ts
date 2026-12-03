/**
 * The size of the browser we quote on the site, taken from the latest release.
 *
 * Each release publishes `sizes.json`, mapping target triple to the unpacked
 * binary's bytes. Compressed asset sizes would understate the download, so the
 * release measures the binary inside each archive. The site quotes the largest
 * one, which is conservative: no platform is promised a smaller binary than it gets.
 *
 * `releases/latest/download/<asset>` is GitHub's stable alias for the newest
 * release's asset, so this follows a release without an API token or rate limit.
 */
const SIZES_URL =
  "https://github.com/tinybrowser-dev/tinybrowser/releases/latest/download/sizes.json"

/** Quoted when the fetch fails (offline or a release before `sizes.json` existed). */
const FALLBACK_MB = 19

let cached: Promise<number> | undefined

/** Decimal megabytes, rounded, matching how GitHub and the site write sizes. */
function megabytes(bytes: number): number {
  return Math.round(bytes / 1_000_000)
}

async function fetchBinarySizeMb(): Promise<number> {
  try {
    const response = await fetch(SIZES_URL)
    if (!response.ok) throw new Error(`sizes.json returned HTTP ${response.status}`)

    const sizes = (await response.json()) as Record<string, number>
    const largest = Math.max(...Object.values(sizes))
    if (!Number.isFinite(largest) || largest <= 0) throw new Error("sizes.json has no sizes")

    return megabytes(largest)
  } catch (error) {
    console.warn(`release: ${(error as Error).message}; quoting ${FALLBACK_MB} MB`)
    return FALLBACK_MB
  }
}

/** Largest unpacked binary in the latest release, in decimal MB. Fetched once per build. */
export function binarySizeMb(): Promise<number> {
  cached ??= fetchBinarySizeMb()
  return cached
}
