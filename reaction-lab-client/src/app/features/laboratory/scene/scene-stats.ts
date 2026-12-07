import { ChangeDetectionStrategy, Component, DestroyRef, inject, signal } from "@angular/core";
import { LabRenderer, RendererStat } from "../../../engine/lab-renderer";

interface SceneStatsSnapshot {
    readonly framesPerSecond: number;
    readonly frameMilliseconds: number;
    readonly qualityLevel: string;
    readonly details: readonly RendererStat[];
}

const REFRESH_MS = 500;

@Component({
    selector: 'app-scene-stats',
    templateUrl: './scene-stats.html',
    styleUrl: './scene-stats.scss',
    changeDetection: ChangeDetectionStrategy.OnPush
})
export class SceneStats {
    protected readonly snapshot = signal<SceneStatsSnapshot>({ framesPerSecond: 0, frameMilliseconds: 0, qualityLevel: '', details: [] });

    private readonly renderer = inject(LabRenderer);

    constructor() {
        let framesAtLastRefresh = this.renderer.stats().framesPresented;
        let lastRefresh = performance.now();
        const timer = setInterval(() => {
            const now = performance.now();
            const stats = this.renderer.stats();

            this.snapshot.set({
                framesPerSecond: Math.round(((stats.framesPresented - framesAtLastRefresh) * 1000) / (now - lastRefresh)),
                frameMilliseconds: Math.round(stats.lastIntervalSeconds * 10000) / 10,
                qualityLevel: stats.qualityLevel,
                details: stats.details
            });
            framesAtLastRefresh = stats.framesPresented;
            lastRefresh = now;
        }, REFRESH_MS);

        inject(DestroyRef).onDestroy(() => clearInterval(timer));
    }
}
