// Dragging things of one group into another order. (Needs "dragDropEnabled": false in tauri.conf.json, or the window
// takes the drags for itself.)

export function moved<T>(list: readonly T[], from: number, to: number): T[] {
  const next = [...list]
  next.splice(to, 0, ...next.splice(from, 1))
  return next
}

/** `key` stands for the thing dragged: its place in the list, or an id. `move` gets the dragged one's and the target's. */
export function reorder(group: string, key: number, move: (from: number, to: number) => void) {
  const type = `application/x-reorder-${group}`
  return (node: HTMLElement) => {
    const mine = (e: DragEvent) => e.dataTransfer?.types.includes(type)
    const listeners: [string, (e: DragEvent) => void][] = [
      ['dragstart', (e) => {
        e.dataTransfer!.setData(type, String(key))
        e.dataTransfer!.effectAllowed = 'move'
      }],
      ['dragover', (e) => {
        if (!mine(e)) return
        e.preventDefault()
        node.dataset.over = ''
      }],
      ['dragleave', () => delete node.dataset.over],
      ['drop', (e) => {
        delete node.dataset.over
        if (!mine(e)) return
        e.preventDefault()
        const from = Number(e.dataTransfer!.getData(type))
        if (from !== key) move(from, key)
      }],
    ]
    node.draggable = true
    for (const [name, listener] of listeners) node.addEventListener(name, listener as EventListener)
    return () => {
      for (const [name, listener] of listeners) node.removeEventListener(name, listener as EventListener)
    }
  }
}
