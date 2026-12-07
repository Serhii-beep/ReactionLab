import type { UnitAnchor } from "../scene/unit-anchor";

export interface PickedAtom {
    readonly unitId: string;
    readonly substanceId: string;
    readonly atomIndex: number;
}

export interface PickedBond {
    readonly unitId: string;
    readonly fromIndex: number;
    readonly toIndex: number;
}

export function pickedAtomOf(json: string | undefined): PickedAtom | null {
    return json === undefined ? null : JSON.parse(json) as PickedAtom;
}

export function pickedBondOf(json: string | undefined): PickedBond | null {
    return json === undefined ? null : JSON.parse(json) as PickedBond;
}

export function anchorOf(values: Float64Array | undefined): UnitAnchor | null {
    return values === undefined ? null : {
        centerX: values[0],
        centerY: values[1],
        radiusPixels: values[2],
        viewportWidth: values[3],
        viewportHeight: values[4],
        onScreen: values[5] === 1
    };
}
