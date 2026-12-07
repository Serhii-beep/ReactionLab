import { BenchCanvas, RendererModule } from "./renderer-module";

const OPEN_TIMEOUT_MILLISECONDS = 10_000;

export async function openBench(module: RendererModule, canvas: HTMLCanvasElement): Promise<BenchCanvas> {
    const opening = module.BenchCanvas.open(canvas, 1, 1);
    let timer: ReturnType<typeof setTimeout> | undefined;
    const timeout = new Promise<never>((_, reject) => {
        timer = setTimeout(() => reject(new Error('WebGPU took too long to start.')), OPEN_TIMEOUT_MILLISECONDS);
    });

    try {
        return await Promise.race([opening, timeout]);
    } catch (error) {
        void opening.then((late) => late.free(), () => null);

        throw error;
    } finally {
        clearTimeout(timer);
    }
}
