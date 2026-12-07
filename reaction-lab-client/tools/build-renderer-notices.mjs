import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const ABOUT_VERSION = '0.9.3';
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const workspace = join(root, '..', 'reaction-lab-desktop');
const output = join(root, 'renderer-wasm');
const crateNotices = join(output, 'rust-crates.txt');
const installedVersion = installedAboutVersion();

if (installedVersion !== ABOUT_VERSION) {
    throw new Error(
        `The renderer's notices need cargo-about ${ABOUT_VERSION}, but ${installedVersion ?? 'none'} is installed. ` +
        `Install it with cargo install cargo-about --version ${ABOUT_VERSION} --features cli --locked.`
    );
}

mkdirSync(output, { recursive: true });
execFileSync(
    'cargo',
    [
        'about', 'generate', '--locked', '--target', 'wasm32-unknown-unknown', '--config', 'about.toml',
        '--manifest-path', 'web/Cargo.toml', '--output-file', crateNotices, 'about-web.hbs'
    ],
    { cwd: workspace, stdio: 'inherit' }
);

const crates = readFileSync(crateNotices, 'utf8').trim();
const ports = readFileSync(join(workspace, 'render', 'THIRD-PARTY-NOTICES.md'), 'utf8').trim();

writeFileSync(join(output, 'THIRD-PARTY-NOTICES.txt'), `${crates}\n\n${'='.repeat(80)}\n\n${ports}\n`);
rmSync(crateNotices);

function installedAboutVersion() {
    try {
        return /cargo-about ([\d.]+)/.exec(execFileSync('cargo', ['about', '--version'], { encoding: 'utf8' }))?.[1] ?? null;
    } catch {
        return null;
    }
}
