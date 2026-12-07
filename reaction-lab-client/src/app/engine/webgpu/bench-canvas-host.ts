import { isDevMode } from "@angular/core";
import { RenderLoop } from "../core/render-loop";
import type { FrameListener } from "../lab-renderer";
import { AnimationFrames } from "./animation-frames";
import { BenchCameraInput } from "./bench-camera-input";
import { notify } from "./listeners";
import { openBench } from "./open-bench";
import { BenchCanvas, RendererModule } from "./renderer-module";
import { surfaceSizeOf } from "./surface-size";

const RESTORE_DELAYS_MILLISECONDS = [0, 1_000, 4_000];

interface FrameAdvance {
    readonly mustPresent: boolean;
    readonly finished: boolean;
}

export class BenchCanvasHost {
    readonly loop: RenderLoop;
    readonly frameListeners = new Set<FrameListener>();
    readonly finishedListeners = new Set<() => void>();
    readonly lostListeners = new Set<() => void>();
    readonly restoredListeners = new Set<() => void>();
    readonly failedListeners = new Set<() => void>();

    private readonly view: Window;
    private readonly frames: AnimationFrames;
    private readonly input: BenchCameraInput;
    private readonly sizeObserver: ResizeObserver;

    private latestSize: ResizeObserverEntry | null = null;
    private restoring = false;
    private failed = false;
    private disposed = false;

    constructor(
        host: HTMLElement,
        private readonly canvas: HTMLCanvasElement,
        private bench: BenchCanvas,
        private readonly module: RendererModule,
        private readonly release: (bench: BenchCanvas | null) => void
    ) {
        this.view = host.ownerDocument.defaultView ?? window;
        this.frames = new AnimationFrames(this.view);
        canvas.style.display = 'block';
        canvas.style.width = '100%';
        canvas.style.height = '100%';
        this.loop = new RenderLoop({
            setAnimationLoop: (tick) => this.frames.run(tick),
            present: () => this.guarded((live) => this.present(live), undefined)
        }, host.ownerDocument);
        this.input = new BenchCameraInput(host, canvas, () => this.bench);
        this.sizeObserver = new ResizeObserver(([entry]) => this.resize(entry, true));

        try {
            this.sizeObserver.observe(host, { box: 'device-pixel-content-box' });
        } catch {
            this.sizeObserver.observe(host);
        }

        this.loop.onUpdate((stepSeconds) => this.guarded((live) => live.step(stepSeconds), undefined));
        this.loop.onRender((deltaSeconds, stepRemainderSeconds) => this.render(deltaSeconds, stepRemainderSeconds));
        this.loop.onPresent((intervalSeconds) => this.govern(intervalSeconds));
    }

    get live(): BenchCanvas | null {
        return this.failed || this.disposed ? null : this.bench;
    }

    dispose(): void {
        this.disposed = true;
        this.sizeObserver.disconnect();
        this.input.dispose();
        this.loop.dispose();
        this.canvas.remove();
        this.release(this.failed || this.restoring ? null : this.bench);
    }

    private render(deltaSeconds: number, stepRemainderSeconds: number): boolean {
        const advance = this.guarded((live) => this.advance(live, deltaSeconds, stepRemainderSeconds), null);

        if (advance === null) {
            return false;
        }

        if (advance.finished) {
            notify(this.finishedListeners);
        }

        notify(this.frameListeners);

        return advance.mustPresent;
    }

    private advance(live: BenchCanvas, deltaSeconds: number, stepRemainderSeconds: number): FrameAdvance | null {
        if (this.restoring || live.lost()) {
            void this.restore();

            return null;
        }

        return { mustPresent: live.update(deltaSeconds, stepRemainderSeconds), finished: live.take_finished() };
    }

    private present(live: BenchCanvas): void {
        if (!this.restoring && !live.draw()) {
            this.loop.invalidate();
        }
    }

    private govern(intervalSeconds: number): void {
        if (this.guarded((live) => live.govern(intervalSeconds), false)) {
            this.resize(this.latestSize, false);
            this.loop.invalidate();
        }
    }

    private resize(entry: ResizeObserverEntry | null, reframe: boolean): void {
        if (entry === null) {
            return;
        }

        const { width, height } = entry.contentRect;

        this.latestSize = entry;
        this.loop.suspend(width === 0 || height === 0);

        if (width > 0 && height > 0) {
            this.guarded((live) => {
                const surface = surfaceSizeOf(entry, this.view.devicePixelRatio, live.resolution_scale());

                live.resize(surface.width, surface.height, width, height);

                if (reframe) {
                    live.frame(false);
                }

                this.present(live);
            }, undefined);
        }
    }

    private async restore(): Promise<void> {
        if (this.restoring) {
            return;
        }

        this.restoring = true;
        notify(this.lostListeners);

        const lost = this.bench;
        const restored = await this.reopen();

        if (this.failed) {
            restored?.free();
        } else if (this.disposed) {
            this.release(restored ?? lost);

            if (restored !== null) {
                lost.free();
            }
        } else if (restored === null) {
            this.fail(new Error('WebGPU could not be restored.'));
        } else {
            restored.adopt(lost);
            lost.free();
            this.bench = restored;
            this.restoring = false;
            this.resize(this.latestSize, false);
            notify(this.restoredListeners);
        }
    }

    private async reopen(): Promise<BenchCanvas | null> {
        for (const delay of RESTORE_DELAYS_MILLISECONDS) {
            await new Promise((resolve) => setTimeout(resolve, delay));

            if (this.disposed || this.failed) {
                return null;
            }

            const restored = await openBench(this.module, this.canvas).catch(() => null);

            if (restored !== null) {
                return restored;
            }
        }

        return null;
    }

    private guarded<Result>(call: (live: BenchCanvas) => Result, fallback: Result): Result {
        if (this.failed || this.disposed) {
            return fallback;
        }

        try {
            return call(this.bench);
        } catch (error) {
            this.fail(error);

            return fallback;
        }
    }

    private fail(error: unknown): void {
        if (this.failed) {
            return;
        }

        this.failed = true;
        this.loop.stop();
        this.input.dispose();

        if (isDevMode()) {
            console.error('The WebGPU renderer stopped.', error);
        }

        notify(this.failedListeners);
    }
}
