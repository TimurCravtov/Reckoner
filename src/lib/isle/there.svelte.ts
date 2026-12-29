// Whether the island is there, for the button and the settings in Reckoner's own window.
import { isleIsOn, onIsle } from '../backend/isle'

/** `on` is null where there is no island. */
export const island = $state({ on: null as boolean | null })

/** Keeps up with it, wherever it is shown or removed. */
export function followIsland() {
  isleIsOn().then((on) => (island.on = on), () => {})
  const heard = onIsle((on) => (island.on = on))
  return () => heard.then((stop) => stop(), () => {})
}
