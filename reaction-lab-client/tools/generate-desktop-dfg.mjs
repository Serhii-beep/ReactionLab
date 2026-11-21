import { writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { HalfFloatType, RGFormat } from 'three/src/constants.js';
import { getDFGLUT } from 'three/src/renderers/shaders/DFGLUTData.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const rustFile = join(root, '..', 'reaction-lab-desktop', 'render', 'src', 'dfg_table.rs');
const table = getDFGLUT();
const { width, height, data } = table.image;

if (width !== height || table.format !== RGFormat || table.type !== HalfFloatType) {
    throw new Error('Three\'s DFG table is no longer a square RG half-float texture. Update dfg_texture.rs first.');
}

const valuesPerLine = 8;
const lines = [];

for (let start = 0; start < data.length; start += valuesPerLine) {
    const values = Array.from(
        data.slice(start, start + valuesPerLine),
        (value) => `0x${value.toString(16).padStart(4, '0')}`,
    );

    lines.push(`    ${values.join(', ')},`);
}

writeFileSync(rustFile, [
    '// Generated from three\'s DFGLUTData.js by `npm run desktop-dfg`. Update three, not this file.',
    '',
    `pub(crate) const DFG_TABLE_SIZE: u32 = ${width};`,
    '',
    '#[rustfmt::skip]',
    `pub(crate) const DFG_TABLE: [u16; ${data.length}] = [`,
    ...lines,
    '];',
    '',
].join('\n'));

console.log(`Wrote the ${width}×${height} DFG table to ${rustFile}.`);
