import { readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const CRATE_HASHED_NAME = /_[0-9a-f]{16}_/;
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const workspace = join(root, '..', 'reaction-lab-desktop');
const output = join(root, 'renderer-wasm');
const declarations = join(root, 'src', 'app', 'engine', 'webgpu', 'reaction-lab-web.d.ts');
const module = join(workspace, 'target', 'wasm32-unknown-unknown', 'web', 'reaction_lab_web.wasm');
const lockedVersion = lockedVersionOf('wasm-bindgen');
const installedVersion = installedBindgenVersion();

if (installedVersion !== lockedVersion) {
    throw new Error(
        `Cargo.lock needs wasm-bindgen ${lockedVersion}, but ${installedVersion ?? 'none'} is installed. ` +
        `Install it with cargo install wasm-bindgen-cli --version ${lockedVersion} --locked.`
    );
}

execFileSync(
    'cargo',
    ['build', '--package', 'reaction-lab-web', '--target', 'wasm32-unknown-unknown', '--profile', 'web', '--locked'],
    { cwd: workspace, stdio: 'inherit' }
);
execFileSync(
    'wasm-bindgen',
    ['--target', 'web', '--remove-name-section', '--remove-producers-section', '--out-dir', output, module],
    { stdio: 'inherit' }
);
writeFileSync(
    declarations,
    readFileSync(join(output, 'reaction_lab_web.d.ts'), 'utf8')
        .replace(/^\/\* tslint:disable \*\/\r?\n/, '')
        .split('\n')
        .filter((line) => !CRATE_HASHED_NAME.test(line))
        .join('\n')
);

function lockedVersionOf(name) {
    const lock = readFileSync(join(workspace, 'Cargo.lock'), 'utf8');
    const version = new RegExp(`name = "${name}"\\r?\\nversion = "([^"]+)"`).exec(lock)?.[1];

    if (version === undefined) {
        throw new Error(`Cargo.lock has no ${name}.`);
    }

    return version;
}

function installedBindgenVersion() {
    try {
        return /wasm-bindgen ([\d.]+)/.exec(execFileSync('wasm-bindgen', ['--version'], { encoding: 'utf8' }))?.[1] ?? null;
    } catch {
        return null;
    }
}
