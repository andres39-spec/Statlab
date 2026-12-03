/**
 * Opening and saving files on the user's computer. Chrome and Edge offer the File
 * System Access API, so Save can write back to the same file. Other browsers fall
 * back to a file input to open, and a download to save.
 */

export interface FileKind {
  /** Shown in the browser's file picker. */
  description: string
  mime: string
  extensions: string[]
}

export interface OpenedFile {
  file: File
  /** Present when the browser can save back to this file. */
  handle: FileSystemFileHandle | null
}

export type SaveResult =
  | { status: 'saved'; name: string; handle: FileSystemFileHandle | null; downloaded: boolean }
  | { status: 'cancelled' }
  | { status: 'failed' }

interface PickerType {
  description: string
  accept: Record<string, string[]>
}

/** The parts of the File System Access API used here (not yet in TypeScript's DOM types). */
interface FileSystemAccess {
  showOpenFilePicker?: (options: { types: PickerType[]; multiple: boolean }) => Promise<FileSystemFileHandle[]>
  showSaveFilePicker?: (options: { suggestedName: string; types: PickerType[] }) => Promise<FileSystemFileHandle>
}

const fileSystemAccess = (): FileSystemAccess => window as Window & FileSystemAccess

const pickerType = (kind: FileKind): PickerType => ({
  description: kind.description,
  accept: { [kind.mime]: kind.extensions },
})

const isAbort = (error: unknown) => error instanceof DOMException && error.name === 'AbortError'

function chooseWithInput(extensions: readonly string[]): Promise<OpenedFile | null> {
  return new Promise((resolve) => {
    const input = document.createElement('input')
    input.type = 'file'
    input.accept = extensions.join(',')
    input.hidden = true
    const finish = (result: OpenedFile | null) => {
      input.remove()
      resolve(result)
    }
    input.addEventListener('change', () => {
      const file = input.files?.[0]
      finish(file ? { file, handle: null } : null)
    })
    input.addEventListener('cancel', () => finish(null))
    document.body.append(input)
    input.click()
  })
}

/** Ask the user for a file. Resolves to null if they cancel. */
export async function chooseFile(kinds: readonly FileKind[]): Promise<OpenedFile | null> {
  const { showOpenFilePicker } = fileSystemAccess()
  if (showOpenFilePicker) {
    try {
      const [handle] = await showOpenFilePicker.call(window, { types: kinds.map(pickerType), multiple: false })
      return { file: await handle.getFile(), handle }
    } catch (error) {
      if (isAbort(error)) return null
      // Not allowed here (for example inside an iframe): use the file input instead.
    }
  }
  return chooseWithInput(kinds.flatMap((kind) => kind.extensions))
}

async function writeTo(handle: FileSystemFileHandle, blob: Blob) {
  const writable = await handle.createWritable()
  await writable.write(blob)
  await writable.close()
}

/**
 * A file name safe for a download: some Chromium browsers save a download whose
 * suggested name has non-ASCII characters (Sin título) as just "download", with no
 * extension. Accents are dropped; other non-ASCII and reserved characters become _.
 */
export function downloadName(name: string): string {
  return name
    .normalize('NFD')
    .replace(/\p{Diacritic}/gu, '')
    .replace(/[^\x20-\x7e]|[/\\:*?"<>|]/g, '_')
}

/** Download a file the browser saves where it keeps downloads. */
export function download(blob: Blob, name: string) {
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = name
  link.hidden = true
  document.body.append(link)
  link.click()
  link.remove()
  window.setTimeout(() => URL.revokeObjectURL(url), 10_000)
}

/**
 * Save a file. With `handle` (a file opened or saved before), write over it without
 * asking. Otherwise ask where to save; browsers without a save picker download it.
 */
export async function saveFile(
  blob: Blob,
  options: { suggestedName: string; kind: FileKind; handle?: FileSystemFileHandle | null },
): Promise<SaveResult> {
  try {
    if (options.handle) {
      await writeTo(options.handle, blob)
      return { status: 'saved', name: options.handle.name, handle: options.handle, downloaded: false }
    }
    const { showSaveFilePicker } = fileSystemAccess()
    if (showSaveFilePicker) {
      try {
        const handle = await showSaveFilePicker.call(window, {
          suggestedName: options.suggestedName,
          types: [pickerType(options.kind)],
        })
        await writeTo(handle, blob)
        return { status: 'saved', name: handle.name, handle, downloaded: false }
      } catch (error) {
        if (isAbort(error)) return { status: 'cancelled' }
        if (!(error instanceof DOMException && error.name === 'SecurityError')) throw error
        // Not allowed here: download instead.
      }
    }
    const name = downloadName(options.suggestedName)
    download(blob, name)
    return { status: 'saved', name, handle: null, downloaded: true }
  } catch {
    return { status: 'failed' }
  }
}
