import { afterNextRender, afterRenderEffect, ChangeDetectionStrategy, Component, computed, DestroyRef, DOCUMENT, effect, ElementRef, inject, isDevMode, signal, untracked, viewChild } from "@angular/core";
import { Theme } from "../../../core/theme/theme";
import { WorkspaceStore } from "../../../state/workspace-store";
import { ElementsClient } from "../../../data/elements/elements-client";
import { SubstanceDetailsClient } from "../../../data/substances/substance-details-client";
import { buildBenchUnits } from "./bench-units";
import { SceneViewport } from "./scene-viewport";
import { SelectionStore } from "../../../state/selection-store";
import { PointerInput } from "../../../engine/interaction/pointer-input";
import { ActivatedRoute } from "@angular/router";
import { SceneStats } from "./scene-stats";
import { ObjectHud, ObjectHudMode } from "./object-hud";
import { resolveHudUnitId } from "./object-hud-anchor";
import { UiStore } from "../../../state/ui-store";
import { RunConductor } from "../run/run-conductor";
import { ReactionRun } from "../run/reaction-run";
import { GraphicsNotices } from "./graphics-notices";
import { MoleculeBuilder } from "../builder/molecule-builder";
import { BuilderScene } from "../builder/builder-scene";
import { HighlightLevelsByUnitId } from "../../../engine/objects/selection-outline";
import { sameHighlightLevels } from "./highlight-levels";
import { BenchConditions } from "./bench-conditions";
import { BenchAtomPick, LabRenderer, sameAtomPick } from "../../../engine/lab-renderer";
import { provideLabRenderer } from "../../../engine/lab-renderer-loader";

const HOVER = 0.6;
const SELECTED = 1;

@Component({
    selector: 'app-scene-canvas',
    templateUrl: './scene-canvas.html',
    styleUrl: './scene-canvas.scss',
    providers: [provideLabRenderer(), RunConductor, GraphicsNotices, BenchConditions],
    changeDetection: ChangeDetectionStrategy.OnPush,
    host: {
        '[class.scene-hovering]': 'hovered() !== null'
    },
    imports: [SceneStats, ObjectHud, BuilderScene]
})
export class SceneCanvas {
    protected readonly hovered = signal<BenchAtomPick | null>(null, { equal: sameAtomPick });
    protected readonly showStats = isDevMode() && inject(ActivatedRoute).snapshot.queryParamMap.has('stats');
    protected readonly hudMode = computed<ObjectHudMode>(() => this.selection.selectedId() === null ? 'hover' : 'selected');
    protected readonly hudUnitId = computed(() =>
        resolveHudUnitId(this.selection.selectedId(), this.clickedUnitId(), this.hovered()?.unitId ?? null, this.units()));
    protected readonly hudSubstance = computed(() => {
        const substanceId = this.selection.selectedId() ?? this.hovered()?.substanceId ?? null;

        return this.workspace.entries().find((entry) => entry.substance.id === substanceId)?.substance ?? null;
    });
    protected readonly hudCount = computed(() => this.workspace.counts().get(this.hudSubstance()?.id ?? '') ?? 0);
    protected readonly builder = inject(MoleculeBuilder);

    private readonly clickedUnitId = signal<string | null>(null);
    private readonly hud = viewChild.required(ObjectHud);
    private readonly document = inject(DOCUMENT);
    private readonly viewport = inject(SceneViewport);
    private readonly host = inject<ElementRef<HTMLElement>>(ElementRef);
    private readonly view = this.document.defaultView ?? window;
    private readonly theme = inject(Theme);
    private readonly workspace = inject(WorkspaceStore);
    private readonly selection = inject(SelectionStore);
    private readonly ui = inject(UiStore);
    private readonly elements = inject(ElementsClient);
    private readonly details = inject(SubstanceDetailsClient);
    private readonly renderer = inject(LabRenderer);
    private readonly pointer = inject(PointerInput);
    private readonly graphicsNotices = inject(GraphicsNotices);
    private readonly conductor = inject(RunConductor);
    private readonly run = inject(ReactionRun);
    private readonly reducedMotion = this.view.matchMedia('(prefers-reduced-motion: reduce)');

    private readonly units = computed(() =>
        buildBenchUnits(this.workspace.entries(), this.details.loaded(), this.elements.table()));

    private readonly highlightLevels = computed<HighlightLevelsByUnitId>(() => {
        const selected = this.selection.selectedId();
        const hovered = this.hovered();
        const highlightLevels = new Map<string, number>();

        for (const unit of this.units()) {
            if (unit.substanceId === selected) {
                highlightLevels.set(unit.id, SELECTED);
            }
        }

        if (hovered && !highlightLevels.has(hovered.unitId)) {
            highlightLevels.set(hovered.unitId, HOVER);
        }

        return highlightLevels;
    }, { equal: sameHighlightLevels });

    private started = false;

    constructor() {
        inject(BenchConditions);
        inject(DestroyRef).onDestroy(this.pointer.bind({
            move: (x, y) => this.hovered.set(this.renderer.pick(x, y)),
            leave: () => this.hovered.set(null),
            click: (x, y) => this.select(this.renderer.pick(x, y)),
            doubleClick: (x, y) => this.focus(this.renderer.pick(x, y))
        }));

        effect(() => {
            for (const entry of this.workspace.entries()) {
                untracked(() => this.details.ensure(entry.substance.id));
            }
        });

        effect(() => {
            const units = this.units();
            const benchHidden = this.run.active() || this.builder.active();

            untracked(() => {
                if (!benchHidden) {
                    this.renderer.coverBench(0, this.started && this.animated());
                    this.renderer.setUnits(units, this.started && this.animated());
                    this.repick();
                }
            });
        });

        effect(() => {
            const highlightLevels = this.highlightLevels();

            untracked(() => this.renderer.setHighlight(highlightLevels));
        });

        effect(() => {
            this.viewport.fitRequests();
            untracked(() => this.renderer.frame(this.animated()));
        })

        effect(() => {
            if (this.run.active()) {
                const coveredPixels = this.viewport.benchCoveredPixels();

                untracked(() => {
                    this.renderer.coverBench(coveredPixels, this.animated());

                    if (!this.animated()) {
                        this.renderer.frame(false);
                    }
                });
            }
        });
        
        afterRenderEffect(() => this.applyTheme());

        afterNextRender(() => this.start());
    }

    protected focusAnchored(): void {
        const unitId = this.hudUnitId();

        if (unitId !== null) {
            this.renderer.focusUnit(unitId, this.animated());
        }
    }

    protected showAbout(): void {
        const substance = this.hudSubstance();

        if (substance) {
            this.ui.openAbout(substance.id);
        }
    }

    protected addAnchored(): void {
        const substance = this.hudSubstance();

        if (substance) {
            this.workspace.add(substance);
        }
    }

    protected removeAnchored(): void {
        const substance = this.hudSubstance();

        if (substance) {
            this.workspace.removeOne(substance.id);
        }
    }

    protected deselect(): void {
        const substance = this.hudSubstance();

        this.selection.clear();
        this.document.getElementById(`bench-chip-${substance?.id}`)?.focus();
    }

    private start(): void {
        this.host.nativeElement.append(this.renderer.canvas);
        this.renderer.setReducedMotion(!this.animated());
        this.renderer.onFrame(() => this.hud().place());
        this.renderer.onGraphicsLost(() => this.graphicsNotices.lost());
        this.renderer.onGraphicsRestored(() => this.graphicsNotices.restored());
        this.renderer.onGraphicsFailed(() => this.graphicsNotices.failed());
        this.conductor.bind(() => this.animated());
        this.renderer.start();
        this.started = true;
    }

    private applyTheme(): void {
        this.renderer.setTheme(this.theme.resolved());
    }

    private animated(): boolean {
        return !this.reducedMotion.matches;
    }

    private select(atom: BenchAtomPick | null): void {
        if (this.run.active()) {
            return;
        }

        if (atom) {
            this.clickedUnitId.set(atom.unitId);
            this.selection.toggle(atom.substanceId);
        } else {
            this.selection.clear();
        }
    }

    private focus(atom: BenchAtomPick | null): void {
        if (this.run.active()) {
            return;
        }

        if (!atom) {
            this.viewport.requestFit();

            return;
        }

        this.clickedUnitId.set(atom.unitId);

        if (!this.selection.isSelected(atom.substanceId)) {
            this.selection.toggle(atom.substanceId);
        }

        this.renderer.focusUnit(atom.unitId, this.animated());
    }

    private repick(): void {
        const last = this.pointer.lastPosition;

        this.hovered.set(last ? this.renderer.pick(last.x, last.y) : null);
    }
}