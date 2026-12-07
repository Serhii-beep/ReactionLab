import { DestroyRef, DOCUMENT, ElementRef, inject, Provider, ProviderToken } from "@angular/core";
import { Disposable, DisposalScope } from "./core/disposal-scope";
import { EngineContext } from "./core/engine-context";
import { ViewportObserver } from "./core/viewport-observer";
import { RenderLoop } from "./core/render-loop";
import { BenchStage } from "./scene/bench-stage";
import { GeometryCache } from "./resources/geometry-cache";
import { MaterialCache } from "./resources/material-cache";
import { LabelAtlas } from "./resources/label-atlas";
import { AtomRenderer } from "./objects/atom-renderer";
import { AtomLabels } from "./objects/atom-labels";
import { BondRenderer } from "./objects/bond-renderer";
import { CameraController } from "./interaction/camera-controller";
import { PickingService } from "./interaction/picking-service";
import { PointerInput } from "./interaction/pointer-input";
import { SelectionOutline } from "./objects/selection-outline";
import { HighlightFade } from "./interaction/highlight-fade";
import { BenchScene } from "./scene/bench-scene";
import { PostProcessingPipeline } from "./rendering/post-processing-pipeline";
import { ContextGuard } from "./core/context-guard";
import { LodController } from "./performance/lod-controller";
import { QualityGovernor } from "./performance/quality-governor";
import { ReactionDirector } from "./animation/reaction-director";
import { ReactionEffects } from "./effects/reaction-effects";
import { RunCamera } from "./cinematography/run-camera";
import { GasVolume } from "./gas/gas-volume";
import { ReactionGas } from "./gas/reaction-gas";
import { ReactionSparks } from "./sparks/reaction-sparks";
import { ReactionLight } from "./rendering/reaction-light";
import { LensShift } from "./core/lens-shift";
import { SymmetryGuides } from "./objects/symmetry-guides";

const HIGHLIGHT_RISE = 0.2;
const HIGHLIGHT_FALL = 0.3;
const WARM_UP_TIMEOUT_MS = 3000;

export function provideEngine(): Provider[] {
    return [...coreProviders(), ...sceneProviders()];
}

function coreProviders(): Provider[] {
    return [
        {
            provide: DisposalScope,
            useFactory: () => {
                const scope = new DisposalScope();

                inject(DestroyRef).onDestroy(() => scope.dispose());

                return scope;
            }
        },
        owned(EngineContext, () => new EngineContext()),
        { provide: GasVolume, useFactory: () => new GasVolume(inject(EngineContext).camera) },
        owned(PostProcessingPipeline, () => new PostProcessingPipeline(inject(EngineContext), inject(GasVolume))),
        owned(ViewportObserver, () => new ViewportObserver(
            hostElement(),
            inject(EngineContext),
            inject(DOCUMENT).defaultView ?? window)),
        {
            provide: LensShift,
            useFactory: () => {
                const lensShift = new LensShift(inject(EngineContext).camera);
                const camera = inject(CameraController);

                inject(ViewportObserver).onResize((width, height) => lensShift.setViewportSize(width, height));
                lensShift.onShift((shiftPixels, width, height) => camera.matchLensShift(shiftPixels, width, height));

                return lensShift;
            }
        },
        owned(RenderLoop, () => {
            const context = inject(EngineContext);
            const loop = new RenderLoop({
                setAnimationLoop: (tick) => context.renderer.setAnimationLoop(tick),
                present: () => {
                    context.renderer.info.reset();
                    context.render();
                }
            }, inject(DOCUMENT));

            inject(ViewportObserver).onResize((width, height) => loop.suspend(width === 0 || height === 0));

            return loop;
        }),
        owned(ContextGuard, () => new ContextGuard(inject(EngineContext), inject(RenderLoop))),
        owned(CameraController, () => new CameraController(inject(EngineContext), hostElement())),
        owned(GeometryCache, () => new GeometryCache()),
        { provide: ReactionLight, useFactory: () => new ReactionLight() },
        owned(MaterialCache, () => new MaterialCache(inject(ReactionLight))),
        owned(LabelAtlas, () => new LabelAtlas(inject(EngineContext)))
    ];
}

function sceneProviders(): Provider[] {
    return [
        owned(BenchStage, () => new BenchStage(inject(EngineContext), inject(PostProcessingPipeline), inject(ReactionLight))),
        owned(AtomRenderer, () => new AtomRenderer(inject(GeometryCache), inject(MaterialCache))),
        owned(BondRenderer, () => new BondRenderer(inject(GeometryCache), inject(MaterialCache))),
        owned(AtomLabels, () => new AtomLabels(inject(LabelAtlas))),
        owned(SelectionOutline, () => new SelectionOutline(inject(GeometryCache))),
        owned(SymmetryGuides, () => new SymmetryGuides(inject(EngineContext).scene)),
        { provide: HighlightFade, useFactory: () => new HighlightFade(HIGHLIGHT_RISE, HIGHLIGHT_FALL) },
        { provide: PickingService, useFactory: () => new PickingService(inject(EngineContext)) },
        { provide: LodController, useFactory: () => new LodController() },
        { provide: QualityGovernor, useFactory: () => new QualityGovernor(inject(PostProcessingPipeline), inject(ViewportObserver), inject(LodController)) },
        { provide: ReactionDirector, useFactory: () => new ReactionDirector() },
        owned(ReactionEffects, () => {
            const renderer = inject(EngineContext).renderer;
            const sparks = new ReactionSparks(renderer);
            const effects = new ReactionEffects(new ReactionGas(renderer, inject(GasVolume), sparks, inject(ReactionLight)), sparks);
            const cancelWarmUp = whenIdle(inject(DOCUMENT).defaultView ?? window, () => effects.warmUp());

            inject(ContextGuard).onRestored(() => effects.restoreContext());
            inject(DestroyRef).onDestroy(cancelWarmUp);

            return effects;
        }),
        owned(RunCamera, () => new RunCamera(
            inject(EngineContext),
            inject(CameraController),
            inject(PointerInput),
            inject(PostProcessingPipeline),
            inject(LensShift))),
        owned(BenchScene, () => new BenchScene({
            context: inject(EngineContext),
            camera: inject(CameraController),
            stage: inject(BenchStage),
            atoms: inject(AtomRenderer),
            bonds: inject(BondRenderer),
            labels: inject(AtomLabels),
            outline: inject(SelectionOutline),
            highlight: inject(HighlightFade),
            picking: inject(PickingService),
            lod: inject(LodController),
            director: inject(ReactionDirector),
            effects: inject(ReactionEffects),
            runCamera: inject(RunCamera),
            lensShift: inject(LensShift)
        }))
    ];
}

function owned<T extends Disposable>(token: ProviderToken<T>, create: () => T): Provider {
    return { provide: token, useFactory: () => inject(DisposalScope).add(create()) };
}

function whenIdle(view: Window, work: () => void): () => void {
    if (typeof view.requestIdleCallback !== 'function') {
        const timer = view.setTimeout(work, WARM_UP_TIMEOUT_MS);

        return () => view.clearTimeout(timer);
    }

    const handle = view.requestIdleCallback(work, { timeout: WARM_UP_TIMEOUT_MS });

    return () => view.cancelIdleCallback(handle);
}

function hostElement(): HTMLElement {
    return inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
}
