import { DestroyRef, DOCUMENT, ElementRef, inject, Injector, isDevMode, Provider, Service, signal } from "@angular/core";
import { PointerInput } from "./interaction/pointer-input";
import { LabRenderer } from "./lab-renderer";
import type { WebGpuRenderers } from "./webgpu/webgpu-renderers";

type RendererFactory = (host: HTMLElement, injector: Injector) => LabRenderer;

const RENDERER_PARAMETER = 'renderer';
const THREE_RENDERER = 'three';

@Service()
export class LabRendererLoader {
    private readonly document = inject(DOCUMENT);
    private readonly prepared = signal(false);

    readonly ready = this.prepared.asReadonly();

    private webGpu: WebGpuRenderers | null = null;
    private three: RendererFactory | null = null;
    private preparing = false;

    prepare(): void {
        if (this.preparing || this.prepared()) {
            return;
        }

        this.preparing = true;
        void this.choose()
            .then(() => this.prepared.set(true), (error: unknown) => this.warn('The lab renderer did not load.', error))
            .finally(() => this.preparing = false);
    }

    create(host: HTMLElement, injector: Injector): LabRenderer {
        if (this.webGpu?.available) {
            return this.webGpu.create(host);
        }

        if (this.three !== null) {
            return this.three(host, injector);
        }

        throw new Error('The lab renderer was not prepared.');
    }

    private async choose(): Promise<void> {
        this.webGpu = await this.openWebGpu();

        if (this.webGpu === null) {
            await this.loadThree();
        }
    }

    private async openWebGpu(): Promise<WebGpuRenderers | null> {
        const view = this.document.defaultView;

        if (view === null || !('gpu' in view.navigator) || new URLSearchParams(view.location.search).get(RENDERER_PARAMETER) === THREE_RENDERER) {
            return null;
        }

        try {
            const { openWebGpuRenderers } = await import('./webgpu/webgpu-renderers');

            return await openWebGpuRenderers(this.document, () => void this.loadThree().catch(() => null));
        } catch (error) {
            this.warn('WebGPU did not start, so the lab draws with three.js.', error);

            return null;
        }
    }

    private async loadThree(): Promise<void> {
        const { createThreeLabRenderer } = await import('./three-lab-renderer');

        this.three = createThreeLabRenderer;
    }

    private warn(message: string, error: unknown): void {
        if (isDevMode()) {
            console.warn(message, error);
        }
    }
}

export function provideLabRenderer(): Provider[] {
    return [
        {
            provide: PointerInput,
            useFactory: () => {
                const input = new PointerInput(inject<ElementRef<HTMLElement>>(ElementRef).nativeElement);

                inject(DestroyRef).onDestroy(() => input.dispose());

                return input;
            }
        },
        {
            provide: LabRenderer,
            useFactory: () => {
                const renderer = inject(LabRendererLoader).create(inject<ElementRef<HTMLElement>>(ElementRef).nativeElement, inject(Injector));

                inject(DestroyRef).onDestroy(() => renderer.dispose());

                return renderer;
            }
        }
    ];
}
