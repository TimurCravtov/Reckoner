// Moving and enlarging a picture in a frame. Points and offsets are measured from the middle of the frame.

export interface Look {
  /** 1 is the whole picture in the frame. */
  zoom: number
  x: number
  y: number
}

export interface Size {
  width: number
  height: number
}

export const WHOLE: Look = { zoom: 1, x: 0, y: 0 }
export const MOST = 40

/** How big the whole picture is drawn. Small ones keep their size; a drawing (SVG) has none and fills the frame. */
export function fitted(picture: Size, frame: Size, drawing: boolean): Size {
  const scale = Math.min(frame.width / picture.width, frame.height / picture.height)
  const by = Math.max(0, drawing ? scale : Math.min(1, scale))
  return { width: picture.width * by, height: picture.height * by }
}

/** No further than the picture's own edges. */
export function held({ zoom, x, y }: Look, fit: Size, frame: Size): Look {
  const keep = (at: number, size: number, room: number) => {
    const most = Math.max(0, (size * zoom - room) / 2)
    return Math.min(most, Math.max(-most, at))
  }
  return { zoom, x: keep(x, fit.width, frame.width), y: keep(y, fit.height, frame.height) }
}

/** Enlarges by a factor, with what is at the point staying there. */
export function zoomedAt(look: Look, factor: number, px: number, py: number): Look {
  const zoom = Math.min(MOST, Math.max(1, look.zoom * factor))
  const by = zoom / look.zoom
  return { zoom, x: px - (px - look.x) * by, y: py - (py - look.y) * by }
}
