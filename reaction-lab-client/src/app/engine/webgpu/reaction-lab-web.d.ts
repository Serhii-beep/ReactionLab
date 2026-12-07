/* eslint-disable */

export class BenchCanvas {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    adopt(previous: BenchCanvas): void;
    anchor_for(unit_id: string): Float64Array | undefined;
    atom_anchor(unit_id: string, atom_index: number): Float64Array | undefined;
    begin_run(script: string, animated: boolean): void;
    bond_anchor(unit_id: string, from_index: number, to_index: number, radius: number): Float64Array | undefined;
    cancel_input(): void;
    cover_bench(covered_pixels: number, animated: boolean): void;
    dragging(): boolean;
    draw(): boolean;
    end_run(): void;
    focus_unit(unit_id: string, animated: boolean): boolean;
    frame(animated: boolean): void;
    govern(interval_seconds: number): boolean;
    gpu_milliseconds(): number | undefined;
    last_interval_seconds(): number;
    lost(): boolean;
    move_pointer(x: number, y: number): void;
    static open(canvas: HTMLCanvasElement, surface_width: number, surface_height: number): Promise<BenchCanvas>;
    pause_run(): void;
    pick(x: number, y: number): string | undefined;
    pick_bond(x: number, y: number, reach: number): string | undefined;
    press(button: number, x: number, y: number): void;
    quality_name(): string;
    release(button: number, x: number, y: number): void;
    reset(): void;
    resize(surface_width: number, surface_height: number, viewport_width: number, viewport_height: number): void;
    resolution_scale(): number;
    resume_run(): void;
    run_seconds(): number;
    scroll(scroll_pixels: number, zooms_lens: boolean, x: number, y: number): void;
    seek_run(seconds: number): void;
    set_ambient(ambient: string): void;
    set_dark(dark: boolean): void;
    set_highlight(level_by_unit_id: string): void;
    set_reduced_motion(reduced: boolean): void;
    set_symmetry_guides(guides?: string | null): void;
    set_units(units: string, animated: boolean): void;
    step(step_seconds: number): void;
    take_finished(): boolean;
    time_gpu(): void;
    touch_down(finger: number, x: number, y: number): void;
    touch_move(finger: number, x: number, y: number): void;
    touch_up(finger: number): void;
    update(delta_seconds: number, step_remainder_seconds: number): boolean;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_benchcanvas_free: (a: number, b: number) => void;
    readonly benchcanvas_adopt: (a: number, b: number) => void;
    readonly benchcanvas_anchor_for: (a: number, b: number, c: number) => [number, number];
    readonly benchcanvas_atom_anchor: (a: number, b: number, c: number, d: number) => [number, number];
    readonly benchcanvas_begin_run: (a: number, b: number, c: number, d: number) => [number, number];
    readonly benchcanvas_bond_anchor: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly benchcanvas_cancel_input: (a: number) => void;
    readonly benchcanvas_cover_bench: (a: number, b: number, c: number) => void;
    readonly benchcanvas_dragging: (a: number) => number;
    readonly benchcanvas_draw: (a: number) => number;
    readonly benchcanvas_end_run: (a: number) => void;
    readonly benchcanvas_focus_unit: (a: number, b: number, c: number, d: number) => number;
    readonly benchcanvas_frame: (a: number, b: number) => void;
    readonly benchcanvas_govern: (a: number, b: number) => number;
    readonly benchcanvas_gpu_milliseconds: (a: number) => [number, number];
    readonly benchcanvas_last_interval_seconds: (a: number) => number;
    readonly benchcanvas_lost: (a: number) => number;
    readonly benchcanvas_move_pointer: (a: number, b: number, c: number) => void;
    readonly benchcanvas_open: (a: any, b: number, c: number) => any;
    readonly benchcanvas_pause_run: (a: number) => void;
    readonly benchcanvas_pick: (a: number, b: number, c: number) => [number, number];
    readonly benchcanvas_pick_bond: (a: number, b: number, c: number, d: number) => [number, number];
    readonly benchcanvas_press: (a: number, b: number, c: number, d: number) => void;
    readonly benchcanvas_quality_name: (a: number) => [number, number];
    readonly benchcanvas_release: (a: number, b: number, c: number, d: number) => void;
    readonly benchcanvas_reset: (a: number) => void;
    readonly benchcanvas_resize: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly benchcanvas_resolution_scale: (a: number) => number;
    readonly benchcanvas_resume_run: (a: number) => void;
    readonly benchcanvas_run_seconds: (a: number) => number;
    readonly benchcanvas_scroll: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly benchcanvas_seek_run: (a: number, b: number) => void;
    readonly benchcanvas_set_ambient: (a: number, b: number, c: number) => [number, number];
    readonly benchcanvas_set_dark: (a: number, b: number) => void;
    readonly benchcanvas_set_highlight: (a: number, b: number, c: number) => [number, number];
    readonly benchcanvas_set_reduced_motion: (a: number, b: number) => void;
    readonly benchcanvas_set_symmetry_guides: (a: number, b: number, c: number) => [number, number];
    readonly benchcanvas_set_units: (a: number, b: number, c: number, d: number) => [number, number];
    readonly benchcanvas_step: (a: number, b: number) => void;
    readonly benchcanvas_take_finished: (a: number) => number;
    readonly benchcanvas_time_gpu: (a: number) => void;
    readonly benchcanvas_touch_down: (a: number, b: number, c: number, d: number) => void;
    readonly benchcanvas_touch_move: (a: number, b: number, c: number, d: number) => void;
    readonly benchcanvas_touch_up: (a: number, b: number) => void;
    readonly benchcanvas_update: (a: number, b: number, c: number) => number;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
