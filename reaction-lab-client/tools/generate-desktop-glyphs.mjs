import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';

const require = createRequire(import.meta.url);
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const render = join(root, '..', 'reaction-lab-desktop', 'render');
const troika = dirname(dirname(require.resolve('troika-three-text')));
const troikaRequire = createRequire(join(troika, 'package.json'));
const fontFile = require.resolve('@fontsource/inter/files/inter-latin-600-normal.woff');
const fontUrl = 'inter-latin-600-normal.woff';
const glyphSize = 64;
const sdfMargin = 1 / 16;
const sdfExponent = 9;
const chargeMagnitudes = [1, 2, 3, 4, 5, 6, 7, 8, 9];
const minus = '−';

globalThis.self = globalThis;
globalThis.XMLHttpRequest = class {
    open(method, url) {
        expect(url === fontUrl, `troika asked for ${url}, not the label font.`);
    }

    send() {
        const font = readFileSync(fontFile);

        this.status = 200;
        this.response = font.buffer.slice(font.byteOffset, font.byteOffset + font.byteLength);
        this.onload();
    }
};

const fontParserModule = await load(join(troika, 'src', 'FontParser.js'));
const fontParser = await fontParserModule.default.onMainThread._getInitResult();
const { createFontResolver } = await load(join(troika, 'src', 'FontResolver.js'));
const { createTypesetter } = await load(join(troika, 'src', 'Typesetter.js'));
const resolverClientModule = await load(join(troika, 'libs', 'unicode-font-resolver-client.factory.js'));
const bidi = (await load(troikaRequire.resolve('bidi-js'))).default();
const { generate: generateField } = (await load(troikaRequire.resolve('webgl-sdf-generator'))).default().javascript;
const fontResolver = createFontResolver(fontParser, resolverClientModule.default());
const { typeset } = createTypesetter(fontResolver, bidi);
const elements = readFileSync(join(root, '..', 'data', 'catalog', 'v1', 'elements.jsonl'), 'utf8')
    .trim()
    .split('\n')
    .map((line) => JSON.parse(line));
const charges = chargeMagnitudes.flatMap((magnitude) => ['+', minus].map((sign) => chargeText(magnitude, sign)));
const texts = [...elements.map((element) => element.symbol), ...charges];
const layerByGlyphId = new Map();
const fields = [];
const layouts = [];

for (const text of texts) {
    const result = await typesetText(text);
    const unitsPerEm = result.fontData[0].unitsPerEm;

    expect(result.fontData.length === 1, `"${text}" needs a fallback font.`);

    const glyphs = [...result.glyphIds].map((glyphId, index) => {
        const { path, pathBounds } = result.glyphData[fontUrl][glyphId];
        const extent = Math.max(pathBounds[2] - pathBounds[0], pathBounds[3] - pathBounds[1]);
        const margin = extent / glyphSize * (sdfMargin * glyphSize + 0.5);
        const viewBox = pathBounds.map((bound, side) => side < 2 ? bound - margin : bound + margin);

        if (!layerByGlyphId.has(glyphId)) {
            const maxDistance = Math.max(viewBox[2] - viewBox[0], viewBox[3] - viewBox[1]);

            layerByGlyphId.set(glyphId, fields.length);
            fields.push(generateField(glyphSize, glyphSize, path, viewBox, maxDistance, sdfExponent));
        }

        const glyphX = result.glyphPositions[index * 2];
        const glyphY = result.glyphPositions[index * 2 + 1];
        const [left, bottom, right, top] = viewBox.map((bound) => bound / unitsPerEm);

        return { layer: layerByGlyphId.get(glyphId), bounds: [glyphX + left, glyphY + bottom, glyphX + right, glyphY + top] };
    });

    layouts.push({ text, glyphs });
}

mkdirSync(join(render, 'assets'), { recursive: true });
writeFileSync(join(render, 'assets', 'label_glyphs.bin'), Buffer.concat(fields.map((field) => Buffer.from(field))));
writeFileSync(join(render, 'src', 'label_glyph_layouts.rs'), rustTable());

console.log(`Wrote ${fields.length} glyph fields and ${layouts.length} label layouts to ${render}.`);

function typesetText(text) {
    return new Promise((resolve) => typeset({
        text,
        font: [{ label: 'user', src: fontUrl }],
        fontSize: 1,
        sdfGlyphSize: glyphSize,
        anchorX: 'center',
        anchorY: 'middle',
        lineHeight: 'normal',
        letterSpacing: 0,
        whiteSpace: 'normal',
        maxWidth: Infinity,
        textAlign: 'left',
        textIndent: 0,
        direction: 'auto',
        overflowWrap: 'normal'
    }, resolve));
}

function rustTable() {
    const rows = layouts.map(({ text, glyphs }) => {
        const quads = glyphs.map(({ layer, bounds }) => {
            const values = bounds.map(float).join(', ');

            return `GlyphQuad { layer: ${layer}, bounds: [${values}] }`;
        });

        return `    LabelGlyphLayout { text: "${text}", glyphs: &[${quads.join(', ')}] },`;
    });

    return [
        '// Generated from troika-three-text and Inter 600 by `npm run desktop-glyphs`. Update them, not this file.',
        '',
        'use crate::glyph_quad::GlyphQuad;',
        'use crate::label_glyph_layout::LabelGlyphLayout;',
        '',
        `pub(crate) const LABEL_GLYPH_SIZE: u32 = ${glyphSize};`,
        `pub(crate) const LABEL_GLYPH_COUNT: u32 = ${fields.length};`,
        '',
        '#[rustfmt::skip]',
        `pub(crate) const LABEL_GLYPH_LAYOUTS: [LabelGlyphLayout; ${layouts.length}] = [`,
        ...rows,
        '];',
        ''
    ].join('\n');
}

function float(value) {
    const single = Math.fround(value);
    const digits = [1, 2, 3, 4, 5, 6, 7, 8, 9].find((precision) => roundTrips(single, precision));
    const text = String(Number(single.toPrecision(digits)));

    return text.includes('.') || text.includes('e') ? text : `${text}.0`;
}

function roundTrips(single, precision) {
    return Math.fround(Number(single.toPrecision(precision))) === single;
}

function chargeText(magnitude, sign) {
    return magnitude === 1 ? sign : `${magnitude}${sign}`;
}

async function load(file) {
    return import(pathToFileURL(file).href);
}

function expect(condition, message) {
    if (!condition) {
        throw new Error(`${message} Update the desktop renderer first.`);
    }
}
