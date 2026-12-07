import type { ReactionScript } from "./animation/reaction-script";
import type { HighlightLevelsByUnitId } from "./objects/selection-outline";
import type { SymmetryGuideSet } from "./objects/symmetry-guides";
import type { BenchAmbient } from "./scene/bench-ambient";
import type { LayoutUnit } from "./scene/bench-layout";
import type { UnitAnchor } from "./scene/unit-anchor";
import type { LookName } from "./rendering/look";

export interface BenchAtomPick {
    readonly unitId: string;
    readonly substanceId: string;
    readonly pickId?: string;
}

export interface BenchBondPick {
    readonly from: BenchAtomPick;
    readonly to: BenchAtomPick;
}

export interface RendererStat {
    readonly label: string;
    readonly value: string;
}

export interface RendererStats {
    readonly framesPresented: number;
    readonly lastIntervalSeconds: number;
    readonly qualityLevel: string;
    readonly details: readonly RendererStat[];
}

export type FrameListener = () => void;

export function sameAtomPick(first: BenchAtomPick | null, second: BenchAtomPick | null): boolean {
    return first === second
        || (first !== null && second !== null && first.unitId === second.unitId && first.substanceId === second.substanceId && first.pickId === second.pickId);
}

export abstract class LabRenderer {
    abstract readonly canvas: HTMLCanvasElement;
    abstract readonly runSeconds: number;

    abstract start(): void;
    abstract onFrame(listener: FrameListener): () => void;
    abstract invalidate(): void;
    abstract setReducedMotion(reduced: boolean): void;
    abstract setTheme(look: LookName): void;
    abstract setUnits(units: readonly LayoutUnit[], animated: boolean): void;
    abstract setHighlight(levels: HighlightLevelsByUnitId): void;
    abstract setAmbient(ambient: BenchAmbient): void;
    abstract setSymmetryGuides(guides: SymmetryGuideSet | null): void;
    abstract coverBench(coveredPixels: number, animated: boolean): void;
    abstract frame(animated: boolean): void;
    abstract focusUnit(unitId: string, animated: boolean): void;
    abstract pick(clientX: number, clientY: number): BenchAtomPick | null;
    abstract pickBond(clientX: number, clientY: number, reach: number): BenchBondPick | null;
    abstract anchorFor(unitId: string): UnitAnchor | null;
    abstract atomAnchor(unitId: string, atomIndex: number): UnitAnchor | null;
    abstract bondAnchor(unitId: string, fromIndex: number, toIndex: number, radius: number): UnitAnchor | null;
    abstract beginRun(script: ReactionScript, animated: boolean): void;
    abstract pauseRun(): void;
    abstract resumeRun(): void;
    abstract seekRun(seconds: number): void;
    abstract endRun(): void;
    abstract onRunFinished(listener: () => void): () => void;
    abstract onGraphicsLost(listener: () => void): () => void;
    abstract onGraphicsRestored(listener: () => void): () => void;
    abstract onGraphicsFailed(listener: () => void): () => void;
    abstract stats(): RendererStats;
    abstract dispose(): void;
}
