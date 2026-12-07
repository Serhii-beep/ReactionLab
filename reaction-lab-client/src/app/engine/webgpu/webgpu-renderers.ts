import type { LabRenderer } from "../lab-renderer";
import { openBench } from "./open-bench";
import { BenchCanvas, loadRendererModule, RendererModule } from "./renderer-module";
import { WebGpuLabRenderer } from "./webgpu-lab-renderer";

export async function openWebGpuRenderers(document: Document, onUnavailable: () => void): Promise<WebGpuRenderers> {
    const module = await loadRendererModule(document.baseURI);
    const canvas = document.createElement('canvas');
    const bench = await openBench(module, canvas);

    return new WebGpuRenderers(module, canvas, bench, onUnavailable);
}

export class WebGpuRenderers {
    private spare: BenchCanvas | null;

    constructor(
        private readonly module: RendererModule,
        private readonly canvas: HTMLCanvasElement,
        bench: BenchCanvas,
        private readonly onUnavailable: () => void
    ) {
        this.spare = bench;
    }

    get available(): boolean {
        return this.spare !== null;
    }

    create(host: HTMLElement): LabRenderer {
        const bench = this.spare;

        if (bench === null) {
            throw new Error('The WebGPU bench is already in use.');
        }

        this.spare = null;

        return new WebGpuLabRenderer(host, this.canvas, bench, this.module, (returned) => this.release(returned));
    }

    private release(bench: BenchCanvas | null): void {
        try {
            bench?.reset();
            this.spare = bench;
        } catch {
            this.spare = null;
        }

        if (this.spare === null) {
            this.onUnavailable();
        }
    }
}
