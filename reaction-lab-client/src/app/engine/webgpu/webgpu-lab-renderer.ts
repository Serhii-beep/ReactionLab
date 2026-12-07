import type { ReactionScript } from "../animation/reaction-script";
import { BenchAtomPick, BenchBondPick, FrameListener, LabRenderer, RendererStats } from "../lab-renderer";
import type { HighlightLevelsByUnitId } from "../objects/selection-outline";
import type { SymmetryGuideSet } from "../objects/symmetry-guides";
import type { LookName } from "../rendering/look";
import type { BenchAmbient } from "../scene/bench-ambient";
import type { LayoutUnit } from "../scene/bench-layout";
import type { UnitAnchor } from "../scene/unit-anchor";
import { anchorOf, pickedAtomOf, pickedBondOf } from "./bench-canvas-replies";
import { BenchCanvasHost } from "./bench-canvas-host";
import { subscribe } from "./listeners";
import { BenchCanvas, RendererModule } from "./renderer-module";
import { ambientJson, guidesJson, highlightJson, scriptJson, unitsJson } from "./scene-descriptions";

export class WebGpuLabRenderer extends LabRenderer {
    private readonly host: BenchCanvasHost;

    private units: readonly LayoutUnit[] = [];

    constructor(
        element: HTMLElement,
        readonly canvas: HTMLCanvasElement,
        bench: BenchCanvas,
        module: RendererModule,
        release: (bench: BenchCanvas | null) => void
    ) {
        super();
        this.host = new BenchCanvasHost(element, canvas, bench, module, release);
    }

    get runSeconds(): number {
        return this.live?.run_seconds() ?? 0;
    }

    start(): void {
        this.host.loop.start();
    }

    onFrame(listener: FrameListener): () => void {
        return subscribe(this.host.frameListeners, listener);
    }

    invalidate(): void {
        this.host.loop.invalidate();
    }

    setReducedMotion(reduced: boolean): void {
        this.live?.set_reduced_motion(reduced);
    }

    setTheme(look: LookName): void {
        this.live?.set_dark(look === 'dark');
        this.invalidate();
    }

    setUnits(units: readonly LayoutUnit[], animated: boolean): void {
        this.units = units;
        this.live?.set_units(unitsJson(units), animated);
        this.invalidate();
    }

    setHighlight(levels: HighlightLevelsByUnitId): void {
        this.live?.set_highlight(highlightJson(levels));
        this.invalidate();
    }

    setAmbient(ambient: BenchAmbient): void {
        this.live?.set_ambient(ambientJson(ambient));
        this.invalidate();
    }

    setSymmetryGuides(guides: SymmetryGuideSet | null): void {
        this.live?.set_symmetry_guides(guides === null ? undefined : guidesJson(guides));
        this.invalidate();
    }

    coverBench(coveredPixels: number, animated: boolean): void {
        this.live?.cover_bench(coveredPixels, animated);
        this.invalidate();
    }

    frame(animated: boolean): void {
        this.live?.frame(animated);
        this.invalidate();
    }

    focusUnit(unitId: string, animated: boolean): void {
        this.live?.focus_unit(unitId, animated);
        this.invalidate();
    }

    pick(clientX: number, clientY: number): BenchAtomPick | null {
        const { x, y } = this.canvasPoint(clientX, clientY);
        const picked = pickedAtomOf(this.live?.pick(x, y));

        return picked && { unitId: picked.unitId, substanceId: picked.substanceId, pickId: this.atomOf(picked.unitId, picked.atomIndex)?.pickId };
    }

    pickBond(clientX: number, clientY: number, reach: number): BenchBondPick | null {
        const { x, y } = this.canvasPoint(clientX, clientY);
        const picked = pickedBondOf(this.live?.pick_bond(x, y, reach));
        const unit = this.units.find((candidate) => candidate.id === picked?.unitId);

        if (picked === null || unit === undefined) {
            return null;
        }

        const end = (atomIndex: number): BenchAtomPick =>
            ({ unitId: unit.id, substanceId: unit.substanceId, pickId: unit.atoms[atomIndex]?.pickId });

        return { from: end(picked.fromIndex), to: end(picked.toIndex) };
    }

    anchorFor(unitId: string): UnitAnchor | null {
        return anchorOf(this.live?.anchor_for(unitId));
    }

    atomAnchor(unitId: string, atomIndex: number): UnitAnchor | null {
        return anchorOf(this.live?.atom_anchor(unitId, atomIndex));
    }

    bondAnchor(unitId: string, fromIndex: number, toIndex: number, radius: number): UnitAnchor | null {
        return anchorOf(this.live?.bond_anchor(unitId, fromIndex, toIndex, radius));
    }

    beginRun(script: ReactionScript, animated: boolean): void {
        this.live?.begin_run(scriptJson(script), animated);
        this.invalidate();
    }

    pauseRun(): void {
        this.live?.pause_run();
    }

    resumeRun(): void {
        this.live?.resume_run();
    }

    seekRun(seconds: number): void {
        this.live?.seek_run(seconds);
        this.invalidate();
    }

    endRun(): void {
        this.live?.end_run();
        this.invalidate();
    }

    onRunFinished(listener: () => void): () => void {
        return subscribe(this.host.finishedListeners, listener);
    }

    onGraphicsLost(listener: () => void): () => void {
        return subscribe(this.host.lostListeners, listener);
    }

    onGraphicsRestored(listener: () => void): () => void {
        return subscribe(this.host.restoredListeners, listener);
    }

    onGraphicsFailed(listener: () => void): () => void {
        return subscribe(this.host.failedListeners, listener);
    }

    stats(): RendererStats {
        return {
            framesPresented: this.host.loop.frames,
            lastIntervalSeconds: this.live?.last_interval_seconds() ?? 0,
            qualityLevel: this.live?.quality_name() ?? 'stopped',
            details: [{ label: 'renderer', value: 'WebGPU' }]
        };
    }

    dispose(): void {
        this.host.dispose();
    }

    private get live(): BenchCanvas | null {
        return this.host.live;
    }

    private canvasPoint(clientX: number, clientY: number): { readonly x: number; readonly y: number } {
        const bounds = this.canvas.getBoundingClientRect();

        return { x: clientX - bounds.left, y: clientY - bounds.top };
    }

    private atomOf(unitId: string, atomIndex: number): LayoutUnit['atoms'][number] | undefined {
        return this.units.find((unit) => unit.id === unitId)?.atoms[atomIndex];
    }
}
