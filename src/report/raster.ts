// A graph as a PNG picture, for slides and documents that take images: the SVG drawn on a canvas
// at twice its size on a white background. Browser only.
import { drawingToSvg, PRINT_PALETTE, type Drawing } from '../charts/shapes'

export async function drawingToPng(drawing: Drawing, scale = 2): Promise<Blob> {
  const svg = new Blob([drawingToSvg(drawing, PRINT_PALETTE)], { type: 'image/svg+xml' })
  const url = URL.createObjectURL(svg)
  try {
    const image = new Image()
    image.src = url
    await image.decode()
    const canvas = document.createElement('canvas')
    canvas.width = Math.round(drawing.width * scale)
    canvas.height = Math.round(drawing.height * scale)
    const context = canvas.getContext('2d')
    if (!context) throw new Error('No canvas')
    context.fillStyle = PRINT_PALETTE.paper
    context.fillRect(0, 0, canvas.width, canvas.height)
    context.drawImage(image, 0, 0, canvas.width, canvas.height)
    return await new Promise<Blob>((resolve, reject) => canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error('No PNG'))), 'image/png'))
  } finally {
    URL.revokeObjectURL(url)
  }
}
