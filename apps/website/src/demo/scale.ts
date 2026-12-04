const scales = new WeakMap<HTMLCanvasElement, number>()

export function setCanvasScale(canvas: HTMLCanvasElement, scale: number): void {
  scales.set(canvas, scale)
}

export function canvasScale(canvas: HTMLCanvasElement): number {
  return scales.get(canvas) ?? 1
}
