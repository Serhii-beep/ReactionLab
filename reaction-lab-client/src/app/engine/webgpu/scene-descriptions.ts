import type { Color, Vector3 } from "three";
import type { ReactionScript } from "../animation/reaction-script";
import type { HighlightLevelsByUnitId } from "../objects/selection-outline";
import type { SymmetryGuideSet } from "../objects/symmetry-guides";
import type { BenchAmbient } from "../scene/bench-ambient";
import type { LayoutUnit, UnitAtom } from "../scene/bench-layout";

export function unitsJson(units: readonly LayoutUnit[]): string {
    return JSON.stringify(units.map(unitDescription));
}

export function scriptJson(script: ReactionScript): string {
    const { gas, precipitate } = script;

    return JSON.stringify({
        durationSeconds: script.durationSeconds,
        phases: script.phases,
        energetics: script.energetics,
        ambientKelvin: script.ambientKelvin,
        massBySymbol: Object.fromEntries(script.massBySymbol),
        randomSeed: script.randomSeed,
        gas: gas && {
            look: gas.look,
            particles: gas.particles && {
                substanceIds: gas.particles.substanceIds,
                seedSymbol: gas.particles.seedSymbol,
                albedo: rgb(gas.particles.albedo),
                loading: gas.particles.loading
            }
        },
        precipitate: precipitate && {
            substanceId: precipitate.substanceId,
            standIns: precipitate.standIns.map(unitDescription)
        },
        unitsBefore: script.unitsBefore.map(unitDescription),
        unitsAfter: script.unitsAfter.map(unitDescription)
    });
}

export function ambientJson(ambient: BenchAmbient): string {
    return JSON.stringify({ kelvin: ambient.kelvin, phaseBySubstanceId: Object.fromEntries(ambient.phaseBySubstanceId) });
}

export function highlightJson(levels: HighlightLevelsByUnitId): string {
    return JSON.stringify(Object.fromEntries(levels));
}

export function guidesJson(guides: SymmetryGuideSet): string {
    return JSON.stringify({
        center: point(guides.center),
        radius: guides.radius,
        axes: guides.axes.map((axis) => ({ direction: point(axis.direction), order: axis.order })),
        planeNormals: guides.planeNormals.map(point),
        inversionCenter: guides.inversionCenter
    });
}

function unitDescription(unit: LayoutUnit) {
    return {
        id: unit.id,
        substanceId: unit.substanceId,
        atoms: unit.atoms.map(atomDescription),
        bonds: unit.bonds.map(({ from, to, kind }) => ({ from, to, kind })),
        crystallite: unit.crystallite
    };
}

function atomDescription(atom: UnitAtom) {
    return {
        symbol: atom.symbol,
        phase: atom.phase,
        color: rgb(atom.color),
        radius: atom.radius,
        position: point(atom.position),
        ion: atom.ion && { index: atom.ion.index, charge: atom.ion.charge }
    };
}

function rgb(color: Color) {
    return { r: color.r, g: color.g, b: color.b };
}

function point(vector: Vector3) {
    return { x: vector.x, y: vector.y, z: vector.z };
}
