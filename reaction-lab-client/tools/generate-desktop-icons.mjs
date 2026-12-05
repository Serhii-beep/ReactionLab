import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const iconsDir = join(root, 'src', 'app', 'design-system', 'icons');
const rustFile = join(root, '..', 'reaction-lab-desktop', 'ui', 'src', 'icon_name.rs');
const library = JSON.parse(readFileSync(join(root, 'node_modules', 'lucide-static', 'icon-nodes.json'), 'utf8'));
const manifest = JSON.parse(readFileSync(join(iconsDir, 'icons.manifest.json'), 'utf8'));
const missing = manifest.filter((name) => !(name in library));

if (missing.length > 0) {
    throw new Error(`Unknown Lucide icons: ${missing.join(', ')}.`);
}

const names = [...manifest].sort();
const variant = (name) => name.replace(/(^|-)(\w)/g, (_, __, letter) => letter.toUpperCase());

writeFileSync(rustFile, [
    '// Generated from lucide-static by `npm run desktop-icons`. Edit icons.manifest.json, not this file.',
    '',
    '#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]',
    'pub enum IconName {',
    ...names.map((name) => `    ${variant(name)},`),
    '}',
    '',
    '#[rustfmt::skip]',
    'impl IconName {',
    '    pub fn paths(self) -> &\'static [&\'static str] {',
    '        match self {',
    ...names.map((name) => `            Self::${variant(name)} => &[${library[name].map(pathOf).map((path) => JSON.stringify(path)).join(', ')}],`),
    '        }',
    '    }',
    '}',
    '',
].join('\n'));

console.log(`Wrote ${names.length} icons to ${rustFile}.`);

function pathOf([tag, attributes]) {
    const number = (name) => Number(attributes[name] ?? 0);

    switch (tag) {
        case 'path':
            return attributes.d;
        case 'line':
            return `M${number('x1')} ${number('y1')}L${number('x2')} ${number('y2')}`;
        case 'circle': {
            const [centerX, centerY, radius] = [number('cx'), number('cy'), number('r')];

            return `M${centerX - radius} ${centerY}a${radius} ${radius} 0 1 0 ${2 * radius} 0a${radius} ${radius} 0 1 0 ${-2 * radius} 0Z`;
        }
        case 'rect': {
            const [left, top, width, height] = [number('x'), number('y'), number('width'), number('height')];
            const corner = Math.min(number('rx'), width / 2, height / 2);

            if (corner === 0) {
                return `M${left} ${top}h${width}v${height}h${-width}Z`;
            }

            return [
                `M${left + corner} ${top}`,
                `h${width - 2 * corner}`,
                `a${corner} ${corner} 0 0 1 ${corner} ${corner}`,
                `v${height - 2 * corner}`,
                `a${corner} ${corner} 0 0 1 ${-corner} ${corner}`,
                `h${-(width - 2 * corner)}`,
                `a${corner} ${corner} 0 0 1 ${-corner} ${-corner}`,
                `v${-(height - 2 * corner)}`,
                `a${corner} ${corner} 0 0 1 ${corner} ${-corner}`,
                'Z',
            ].join('');
        }
        default:
            throw new Error(`Lucide shape <${tag}> has no path conversion.`);
    }
}
