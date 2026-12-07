export interface SurfaceSize {
    readonly width: number;
    readonly height: number;
}

const MAX_PIXEL_RATIO = 2;

export function surfaceSizeOf(entry: ResizeObserverEntry, devicePixelRatio: number, resolutionScale: number): SurfaceSize {
    const { width, height } = entry.contentRect;
    const pixels = entry.devicePixelContentBoxSize?.[0];
    const scale = Math.min(1, MAX_PIXEL_RATIO / devicePixelRatio) * resolutionScale;

    return {
        width: Math.max(1, pixels ? Math.round(pixels.inlineSize * scale) : Math.floor(width * devicePixelRatio * scale)),
        height: Math.max(1, pixels ? Math.round(pixels.blockSize * scale) : Math.floor(height * devicePixelRatio * scale))
    };
}
