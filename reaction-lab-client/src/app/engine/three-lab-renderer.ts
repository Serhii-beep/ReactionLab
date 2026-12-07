import { DestroyableInjector, Injector } from "@angular/core";
import { Color, Vector3 } from "three";
import { ReactionDirector } from "./animation/reaction-director";
import { ReactionScript } from "./animation/reaction-script";
import { ContextGuard } from "./core/context-guard";
import { tokenColor } from "./core/css-color";
import { EngineContext } from "./core/engine-context";
import { LensShift } from "./core/lens-shift";
import { RenderLoop } from "./core/render-loop";
import { ViewportObserver } from "./core/viewport-observer";
import { provideEngine } from "./engine-providers";
import { BenchAtomPick, BenchBondPick, FrameListener, LabRenderer, RendererStats } from "./lab-renderer";
import { HighlightLevelsByUnitId } from "./objects/selection-outline";
import { SymmetryGuides, SymmetryGuideSet } from "./objects/symmetry-guides";
import { QualityGovernor } from "./performance/quality-governor";
import { LookName, LOOKS } from "./rendering/look";
import { BenchAmbient } from "./scene/bench-ambient";
import { LayoutUnit } from "./scene/bench-layout";
import { BenchScene } from "./scene/bench-scene";
import { BenchStage } from "./scene/bench-stage";
import { UnitAnchor } from "./scene/unit-anchor";

const LIGHT_INK = new Color(0xffffff);

export function createThreeLabRenderer(host: HTMLElement, parent: Injector): LabRenderer {
    return new ThreeLabRenderer(host, Injector.create({ providers: provideEngine(), parent }));
}

class ThreeLabRenderer extends LabRenderer {
    private readonly view: Window;
    private readonly context: EngineContext;
    private readonly loop: RenderLoop;
    private readonly stage: BenchStage;
    private readonly scene: BenchScene;
    private readonly lensShift: LensShift;
    private readonly governor: QualityGovernor;
    private readonly guard: ContextGuard;
    private readonly director: ReactionDirector;
    private readonly guides: SymmetryGuides;
    private readonly frameListeners = new Set<FrameListener>();
    private readonly projected = new Vector3();

    constructor(
        private readonly host: HTMLElement,
        private readonly engine: DestroyableInjector
    ) {
        super();
        this.view = host.ownerDocument.defaultView ?? window;
        this.context = engine.get(EngineContext);
        this.loop = engine.get(RenderLoop);
        this.stage = engine.get(BenchStage);
        this.scene = engine.get(BenchScene);
        this.lensShift = engine.get(LensShift);
        this.governor = engine.get(QualityGovernor);
        this.guard = engine.get(ContextGuard);
        this.director = engine.get(ReactionDirector);
        this.guides = engine.get(SymmetryGuides);

        engine.get(ViewportObserver).onResize((width, height) => {
            this.scene.setViewportSize(width, height);
            this.scene.frame(false);
        });
        this.loop.onUpdate((stepSeconds) => this.director.advance(stepSeconds));
        this.loop.onRender((deltaSeconds, stepRemainderSeconds) => {
            const mustPresent = this.scene.update(deltaSeconds, stepRemainderSeconds);

            for (const listener of this.frameListeners) {
                listener();
            }

            return mustPresent;
        });
        this.loop.onPresent((intervalSeconds) => this.governor.sample(intervalSeconds));
        this.governor.onChange((level) => {
            this.scene.refreshLod();
            this.scene.setEffectsQuality(level);
            this.loop.invalidate();
        });
    }

    get canvas(): HTMLCanvasElement {
        return this.context.canvas;
    }

    get runSeconds(): number {
        return this.director.elapsedSeconds;
    }

    start(): void {
        this.governor.apply(0);
        this.loop.start();
    }

    onFrame(listener: FrameListener): () => void {
        this.frameListeners.add(listener);

        return () => this.frameListeners.delete(listener);
    }

    invalidate(): void {
        this.loop.invalidate();
    }

    setReducedMotion(reduced: boolean): void {
        this.scene.setReducedMotion(reduced);
    }

    setTheme(look: LookName): void {
        this.stage.applyLook(LOOKS[look], (token) => this.token(token));
        this.scene.setAccent(this.token('--accent'));
        this.scene.setLabelInk({ dark: this.token('--cat-ink'), light: LIGHT_INK, ground: this.token('--text-primary') });
        this.loop.invalidate();
    }

    setUnits(units: readonly LayoutUnit[], animated: boolean): void {
        this.scene.setUnits(units, animated);
    }

    setHighlight(levels: HighlightLevelsByUnitId): void {
        this.scene.setHighlight(levels);
    }

    setAmbient(ambient: BenchAmbient): void {
        this.scene.setAmbient(ambient);
    }

    setSymmetryGuides(guides: SymmetryGuideSet | null): void {
        if (guides === null) {
            this.guides.hide();
        } else {
            this.guides.setColor(this.token('--accent'));
            this.guides.show(guides);
        }

        this.loop.invalidate();
    }

    coverBench(coveredPixels: number, animated: boolean): void {
        this.lensShift.cover(coveredPixels, animated);
    }

    frame(animated: boolean): void {
        this.scene.frame(animated);
    }

    focusUnit(unitId: string, animated: boolean): void {
        this.scene.focusUnit(unitId, animated);
    }

    pick(clientX: number, clientY: number): BenchAtomPick | null {
        return this.scene.pick(clientX, clientY);
    }

    pickBond(clientX: number, clientY: number, reach: number): BenchBondPick | null {
        return this.scene.pickBond(clientX, clientY, reach);
    }

    anchorFor(unitId: string): UnitAnchor | null {
        return this.scene.anchorFor(unitId);
    }

    atomAnchor(unitId: string, atomIndex: number): UnitAnchor | null {
        const atom = this.scene.placedAtom(unitId, atomIndex);

        return atom ? this.builderAnchor(atom.position, atom.radius) : null;
    }

    bondAnchor(unitId: string, fromIndex: number, toIndex: number, radius: number): UnitAnchor | null {
        const from = this.scene.placedAtom(unitId, fromIndex);
        const to = this.scene.placedAtom(unitId, toIndex);

        return from && to ? this.builderAnchor(from.position.clone().lerp(to.position, 0.5), radius) : null;
    }

    beginRun(script: ReactionScript, animated: boolean): void {
        this.director.start(script);
        this.scene.beginRun(script, animated);
    }

    pauseRun(): void {
        this.director.pause();
    }

    resumeRun(): void {
        this.director.resume();
    }

    seekRun(seconds: number): void {
        this.director.seek(seconds);
    }

    endRun(): void {
        this.director.stop();
        this.scene.endRun();
    }

    onRunFinished(listener: () => void): () => void {
        return this.director.onFinished(listener);
    }

    onGraphicsLost(listener: () => void): () => void {
        return this.guard.onLost(listener);
    }

    onGraphicsRestored(listener: () => void): () => void {
        return this.guard.onRestored(listener);
    }

    onGraphicsFailed(): () => void {
        return () => undefined;
    }

    stats(): RendererStats {
        const { render, memory } = this.context.renderer.info;

        return {
            framesPresented: this.loop.frames,
            lastIntervalSeconds: this.governor.lastInterval,
            qualityLevel: this.governor.level.name,
            details: [
                { label: 'calls', value: `${render.calls}` },
                { label: 'tris', value: `${render.triangles}` },
                { label: 'resident', value: `${memory.geometries} g - ${memory.textures} t` }
            ]
        };
    }

    dispose(): void {
        this.frameListeners.clear();
        this.engine.destroy();
    }

    private builderAnchor(center: Vector3, radius: number): UnitAnchor {
        const anchor = this.scene.sphereAnchor(center, radius);

        return { ...anchor, onScreen: this.projected.copy(center).project(this.context.camera).z <= 1 };
    }

    private token(token: string): Color {
        return tokenColor(this.host, token, this.view);
    }
}
