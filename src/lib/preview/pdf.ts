// Reading PDFs with Mozilla's pdf.js, which is loaded only when the first one is opened.
import type { PDFDocumentProxy } from 'pdfjs-dist'
import worker from 'pdfjs-dist/legacy/build/pdf.worker.min.mjs?url'

export async function openPdf(url: string) {
  const { getDocument, GlobalWorkerOptions } = await import('pdfjs-dist/legacy/build/pdf.mjs')
  GlobalWorkerOptions.workerSrc = worker
  // Fonts and decoders that some files need; vite.config.ts puts them there.
  const at = (folder: string) => new URL(`/pdfjs/${folder}/`, location.href).href
  return getDocument({ url, cMapUrl: at('cmaps'), standardFontDataUrl: at('standard_fonts'), wasmUrl: at('wasm'), iccUrl: at('iccs') })
}

/** A place in the document, as a link or a section names it. */
export type Dest = string | unknown[] | null

export interface Spot {
  page: number
  /** How far down the page, at scale 1. */
  y: number
}

export async function find(doc: PDFDocumentProxy, dest: Dest): Promise<Spot | null> {
  try {
    const to = typeof dest === 'string' ? await doc.getDestination(dest) : dest
    if (!Array.isArray(to)) return null
    const page = (typeof to[0] === 'number' ? to[0] : await doc.getPageIndex(to[0])) + 1
    const kind = to[1]?.name
    const top = kind === 'XYZ' ? to[3] : kind === 'FitH' || kind === 'FitBH' ? to[2] : kind === 'FitR' ? to[5] : null
    if (typeof top !== 'number') return { page, y: 0 }
    const viewport = (await doc.getPage(page)).getViewport({ scale: 1 })
    return { page, y: Math.max(0, viewport.convertToViewportPoint(0, top)[1]!) }
  } catch {
    // Some files have links that lead nowhere.
    return null
  }
}

export interface Section {
  title: string
  depth: number
  url: string | null
  spot: Spot | null
}

type Outline = Awaited<ReturnType<PDFDocumentProxy['getOutline']>>

/** The sections in the order of the document, the inner ones after the one they are in. */
export async function sections(doc: PDFDocumentProxy): Promise<Section[]> {
  const list: { title: string; depth: number; url: string | null; dest: Dest }[] = []
  const walk = (items: Outline, depth: number) => {
    for (const item of items ?? []) {
      list.push({ title: item.title.trim() || 'Untitled', depth, url: item.url, dest: item.dest })
      walk(item.items, depth + 1)
    }
  }
  walk(await doc.getOutline(), 0)
  return Promise.all(list.map(async ({ dest, ...rest }) => ({ ...rest, spot: await find(doc, dest) })))
}
