import { ChangeDetectionStrategy, Component, computed, DestroyRef, DOCUMENT, effect, ElementRef, inject, signal, untracked, viewChild } from "@angular/core";
import { BenchLayout, layoutBench } from "../../../engine/scene/bench-layout";
import type { UnitAnchor } from "../../../engine/scene/unit-anchor";
import { PointerInput } from "../../../engine/interaction/pointer-input";
import { LabRenderer } from "../../../engine/lab-renderer";
import { tokenColor } from "../../../engine/core/css-color";
import { formatCharge } from "../../../design-system/chemistry/chem-formula-parts";
import { ElementsClient } from "../../../data/elements/elements-client";
import { SceneViewport } from "../scene/scene-viewport";
import { SketchEditor } from "./sketch-editor";
import { SketchAnalysis } from "./sketch-analysis";
import { MoleculeBuilder } from "./molecule-builder";
import { PlacedSketch } from "./sketch-geometry";
import { atomPickId, openValencePickId, pickTargetOf, sketchUnit, SketchPickTarget } from "./sketch-units";
import { indexOfKey, KeyedSelection, keyedSelectionOf } from "./sketch-selection";
import { symmetryGuidesFor } from "./symmetry-guide-set";

type SceneTarget = SketchPickTarget | KeyedSelection;

interface AtomLocation {
    readonly unitId: string;
    readonly atomIndex: number;
}

const BOND_REACH = 0.18;
const BOND_ANCHOR_RADIUS = 0.22;
const RING_GAP = 4;

@Component({
    selector: 'app-builder-scene',
    templateUrl: './builder-scene.html',
    styleUrl: './builder-scene.scss',
    changeDetection: ChangeDetectionStrategy.OnPush,
    host: { 'aria-hidden': 'true' }
})
export class BuilderScene {
    private readonly editor = inject(SketchEditor);
    private readonly analysis = inject(SketchAnalysis);
    private readonly builder = inject(MoleculeBuilder);
    private readonly elements = inject(ElementsClient);
    private readonly viewport = inject(SceneViewport);
    private readonly renderer = inject(LabRenderer);
    private readonly host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    private readonly view = inject(DOCUMENT).defaultView ?? window;
    private readonly reducedMotion = this.view.matchMedia('(prefers-reduced-motion: reduce)');
    private readonly selectionRing = viewChild.required<ElementRef<HTMLElement>>('selectionRing');
    private readonly anchorRing = viewChild.required<ElementRef<HTMLElement>>('anchorRing');
    private readonly hoverRing = viewChild.required<ElementRef<HTMLElement>>('hoverRing');
    private readonly hovered = signal<SceneTarget | null>(null);

    private layout: BenchLayout = layoutBench([]);
    private atomLocationByPickId = new Map<string, AtomLocation>();

    protected readonly charges = computed(() => {
        const placed = this.analysis.placed();

        return placed === null ? [] : placed.description.atoms
            .map((atom, index) => ({
                pickId: atomPickId(placed.sketch.atoms[index].key),
                text: formatCharge(atom.formalCharge),
                inferred: atom.formalChargeInferred
            }))
            .filter((badge) => badge.text !== '');
    });

    constructor() {
        const destroyRef = inject(DestroyRef);

        destroyRef.onDestroy(inject(PointerInput).bind({
            move: (x, y) => this.hovered.set(this.targetAt(x, y)),
            leave: () => this.hovered.set(null),
            click: (x, y, additive) => this.activate(this.targetAt(x, y), additive),
            doubleClick: () => this.renderer.frame(this.animated())
        }));
        destroyRef.onDestroy(this.renderer.onFrame(() => this.placeOverlay()));
        destroyRef.onDestroy(() => this.renderer.setSymmetryGuides(null));

        effect(() => {
            const placed = this.analysis.placed();
            const elements = this.elements.table();

            untracked(() => this.show(placed, new Map(elements.map((element) => [element.symbol, element]))));
        });

        effect(() => {
            const visible = this.builder.showSymmetry() && this.builder.complete();
            const placed = this.analysis.placed();

            untracked(() => this.showSymmetry(visible ? placed : null));
        });

        effect(() => {
            const coveredPixels = this.viewport.benchCoveredPixels();

            untracked(() => {
                this.renderer.coverBench(coveredPixels, this.animated());
                this.renderer.frame(this.animated());
            });
        });
    }

    private show(placed: PlacedSketch | null, elements: Parameters<typeof sketchUnit>[1]): void {
        const units = placed === null || placed.sketch.atoms.length === 0
            ? []
            : [sketchUnit(placed, elements, tokenColor(this.host, '--text-tertiary', this.view))];

        this.layout = layoutBench(units);
        this.atomLocationByPickId = new Map(units.flatMap((unit) => unit.atoms.flatMap((atom, atomIndex) =>
            atom.pickId === undefined ? [] : [[atom.pickId, { unitId: unit.id, atomIndex }] as const])));
        this.renderer.setUnits(units, this.animated());
        this.showSymmetry(this.builder.showSymmetry() && this.builder.complete() ? placed : null);
    }

    private showSymmetry(placed: PlacedSketch | null): void {
        this.renderer.setSymmetryGuides(placed === null ? null : symmetryGuidesFor(placed, this.layout));
    }

    private targetAt(clientX: number, clientY: number): SceneTarget | null {
        const atomTarget = pickTargetOf(this.renderer.pick(clientX, clientY)?.pickId);

        if (atomTarget !== null) {
            return atomTarget;
        }

        const bond = this.renderer.pickBond(clientX, clientY, BOND_REACH);
        const from = pickTargetOf(bond?.from.pickId);
        const to = pickTargetOf(bond?.to.pickId);

        return from?.kind === 'atom' && to?.kind === 'atom' ? { kind: 'bond', fromKey: from.key, toKey: to.key } : null;
    }

    private activate(target: SceneTarget | null, additive: boolean): void {
        const sketch = this.editor.sketch();

        if (target === null) {
            this.editor.clearSelection();
        } else if (target.kind === 'atom') {
            this.whenPresent([indexOfKey(sketch, target.key)], ([atom]) => this.editor.pickAtom(atom, additive));
        } else if (target.kind === 'openValence') {
            this.whenPresent([this.analysis.upToDate() ? indexOfKey(sketch, target.ownerKey) : -1], ([owner]) =>
                this.editor.attachTo(owner, this.builder.element()));
        } else {
            this.whenPresent([indexOfKey(sketch, target.fromKey), indexOfKey(sketch, target.toKey)], ([from, to]) =>
                this.editor.pickBond(from, to));
        }
    }

    private whenPresent(indices: readonly number[], act: (indices: readonly number[]) => void): void {
        if (indices.every((index) => index >= 0)) {
            act(indices);
        }
    }

    private placeOverlay(): void {
        const sketch = this.editor.sketch();
        const selection = keyedSelectionOf(this.editor.selection(), sketch);
        const connectingFrom = this.editor.connectingFrom();
        const anchor = connectingFrom === null ? null : keyedSelectionOf({ kind: 'atom', atom: connectingFrom }, sketch);
        const hovered = this.hovered();

        this.placeRing(this.selectionRing().nativeElement, selection === null ? null : this.anchorOf(selection));
        this.placeRing(this.anchorRing().nativeElement, anchor === null ? null : this.anchorOf(anchor));
        this.placeRing(this.hoverRing().nativeElement, hovered === null ? null : this.anchorOf(hovered));
        this.placeBadges();
    }

    private placeBadges(): void {
        for (const badge of this.host.querySelectorAll<HTMLElement>('[data-pick-id]')) {
            const location = this.atomLocationByPickId.get(badge.dataset['pickId'] ?? '');
            const point = location === undefined ? null : this.renderer.atomAnchor(location.unitId, location.atomIndex);
            const visible = point !== null && point.onScreen;

            badge.style.visibility = visible ? 'visible' : 'hidden';

            if (visible) {
                badge.style.transform = `translate(${Math.round(point.centerX + point.radiusPixels * 0.7)}px, ${Math.round(point.centerY - point.radiusPixels * 1.3)}px)`;
            }
        }
    }

    private placeRing(ring: HTMLElement, anchor: UnitAnchor | null): void {
        const visible = anchor !== null && anchor.onScreen;

        ring.style.visibility = visible ? 'visible' : 'hidden';

        if (visible) {
            const diameter = Math.round(2 * (anchor.radiusPixels + RING_GAP));

            ring.style.width = `${diameter}px`;
            ring.style.height = `${diameter}px`;
            ring.style.transform = `translate(${Math.round(anchor.centerX - diameter / 2)}px, ${Math.round(anchor.centerY - diameter / 2)}px)`;
        }
    }

    private anchorOf(target: SceneTarget): UnitAnchor | null {
        if (target.kind === 'bond') {
            const from = this.atomLocationByPickId.get(atomPickId(target.fromKey));
            const to = this.atomLocationByPickId.get(atomPickId(target.toKey));

            return from && to ? this.renderer.bondAnchor(from.unitId, from.atomIndex, to.atomIndex, BOND_ANCHOR_RADIUS) : null;
        }

        const location = this.atomLocationByPickId.get(target.kind === 'atom' ? atomPickId(target.key) : openValencePickId(target.ownerKey, target.stub));

        return location ? this.renderer.atomAnchor(location.unitId, location.atomIndex) : null;
    }

    private animated(): boolean {
        return !this.reducedMotion.matches;
    }
}
