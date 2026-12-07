import type * as ReactionLabWeb from "./reaction-lab-web";

export type RendererModule = typeof ReactionLabWeb;
export type BenchCanvas = ReactionLabWeb.BenchCanvas;

const MODULE_PATH = 'renderer/reaction_lab_web.js';
const WASM_PATH = 'renderer/reaction_lab_web_bg.wasm';

export async function loadRendererModule(base: string): Promise<RendererModule> {
    const module = await import(/* @vite-ignore */ new URL(MODULE_PATH, base).href) as RendererModule;

    await module.default({ module_or_path: new URL(WASM_PATH, base).href });

    return module;
}
