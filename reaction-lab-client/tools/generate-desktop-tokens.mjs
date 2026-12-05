import { readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { parse as parseScss } from 'postcss-scss';
import { clampRgb, converter, parse as parseColor } from 'culori';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const tokenFile = join(root, 'src', 'app', 'design-system', 'tokens', '_color.scss');
const rustFile = join(root, '..', 'reaction-lab-desktop', 'render', 'src', 'theme_colors.rs');
const tokenDirectory = join(root, 'src', 'app', 'design-system', 'tokens');
const designFile = join(root, '..', 'reaction-lab-desktop', 'ui', 'src', 'design_tokens.rs');
const toLinear = converter('lrgb');

const stylesheet = parseScss(readFileSync(tokenFile, 'utf8'), { from: tokenFile });
const isRoot = (node) => node.type === 'rule' && node.selector === ':root';
const isDarkMixin = (node) => node.type === 'atrule' && node.name === 'mixin' && node.params === 'dark';
const light = declarations(':root', isRoot);
const dark = { ...light, ...declarations('@mixin dark', isDarkMixin) };
const names = Object.keys(dark);

writeFileSync(rustFile, [
    '// Generated from _color.scss by `npm run desktop-tokens`. Edit the tokens, not this file.',
    '',
    'use wgpu::Color;',
    '',
    'pub struct ThemeColors {',
    ...names.map((name) => `    pub ${field(name)}: Color,`),
    '}',
    '',
    'impl ThemeColors {',
    ...theme('LIGHT', 'light', light),
    '',
    ...theme('DARK', 'dark', dark),
    '}',
    '',
    'const fn linear_color(red: f64, green: f64, blue: f64, alpha: f64) -> Color {',
    '    Color { r: red, g: green, b: blue, a: alpha }',
    '}',
    '',
].join('\n'));

console.log(`Wrote ${names.length} colors for each theme to ${rustFile}.`);

const layout = rootTokens('_layout.scss');
const typography = rootTokens('_typography.scss');
const motion = rootTokens('_motion.scss');
const elevation = rootTokens('_elevation.scss');
const designLines = [
    ...Object.entries({ ...layout.normal, ...typography.normal }).flatMap(([name, value]) => lengthConstant(name, value)),
    ...Object.entries(layout.untilDesktop).flatMap(([name, value]) => lengthConstant(`until-desktop-${name}`, value)),
    ...Object.entries(motion.normal).flatMap(([name, value]) => motionConstant(name, value)),
    ...Object.entries(elevation.normal).flatMap(([name, value]) => shadowConstant(name, value)),
    ...Object.entries(elevation.dark).flatMap(([name, value]) => shadowConstant(`dark-${name}`, value)),
];

writeFileSync(designFile, [
    '// Generated from the design tokens by `npm run desktop-tokens`. Edit the tokens, not this file.',
    '',
    'pub struct DesignTokens;',
    '',
    '#[rustfmt::skip]',
    'impl DesignTokens {',
    ...designLines.map((line) => `    ${line}`),
    '}',
    '',
].join('\n'));

console.log(`Wrote ${designLines.length} layout, type, motion and elevation tokens to ${designFile}.`);

function rootTokens(fileName) {
    const path = join(tokenDirectory, fileName);
    const sheet = parseScss(readFileSync(path, 'utf8'), { from: path });
    const collect = (block) => Object.fromEntries(block.nodes
        .filter((node) => node.type === 'decl' && node.prop.startsWith('--'))
        .map((node) => [node.prop.slice(2), node.value.trim()]));
    const normal = collect(sheet.nodes.find(isRoot) ?? { nodes: [] });
    const untilDesktopRule = sheet.nodes.find((node) => node.type === 'atrule' && node.name === 'include' && node.params === 'until-desktop');
    const untilDesktop = untilDesktopRule ? collect(untilDesktopRule.nodes.find(isRoot) ?? { nodes: [] }) : {};
    const darkRule = sheet.nodes.find((node) => node.type === 'rule' && node.selector.includes("data-theme='dark'"));
    const darkMedia = darkRule?.nodes.find((node) => node.type === 'atrule' && node.name === 'media');
    const dark = darkMedia ? collect(darkMedia) : {};

    return { normal, untilDesktop, dark };
}

function constantName(name) {
    return name.replaceAll('-', '_').toUpperCase();
}

function lengthConstant(name, value) {
    const rem = value.match(/^(-?[0-9.]+)rem$/);
    const em = value.match(/^(-?[0-9.]+)em$/);
    const plain = value.match(/^-?[0-9.]+$/);

    if (rem) {
        return [`pub const ${constantName(name)}: f32 = ${literal(Number(rem[1]) * 16)};`];
    }

    if (em) {
        return [`pub const ${constantName(name)}: f32 = ${literal(Number(em[1]))};`];
    }

    if (plain) {
        return [`pub const ${constantName(name)}: f32 = ${literal(Number(value))};`];
    }

    return [];
}

function motionConstant(name, value) {
    const duration = value.match(/^([0-9.]+)ms$/);
    const curve = value.match(/^cubic-bezier\(([^)]+)\)$/);

    if (duration) {
        return [`pub const ${constantName(name)}: f32 = ${literal(Number(duration[1]) / 1000)};`];
    }

    if (curve) {
        return [`pub const ${constantName(name)}: [f32; 4] = [${curve[1].split(',').map((part) => literal(Number(part.trim()))).join(', ')}];`];
    }

    return [];
}

function shadowConstant(name, value) {
    if (!name.startsWith('elevation') && !name.startsWith('dark-elevation')) {
        return [];
    }

    const layers = value.split(/,(?![^(]*\))/).map((layer) => {
        const parts = layer.trim().match(/^(\S+)\s+(\S+)\s+(\S+)\s+oklch\(0% 0 0deg \/ ([0-9.]+)%\)$/);

        if (!parts) {
            throw new Error(`Shadow --${name} is not black offset shadows: ${value}.`);
        }

        const length = (text) => (text === '0' ? 0 : Number(text.replace('rem', '')) * 16);

        return `[${[length(parts[1]), length(parts[2]), length(parts[3]), Number(parts[4]) / 100].map(literal).join(', ')}]`;
    });

    return [`pub const ${constantName(name)}: [[f32; 4]; ${layers.length}] = [${layers.join(', ')}];`];
}

function declarations(blockName, matches) {
    const block = stylesheet.nodes.find(matches);

    if (!block) {
        throw new Error(`The ${blockName} block is missing from ${tokenFile}.`);
    }

    return Object.fromEntries(block.nodes
        .filter((node) => node.type === 'decl' && node.prop.startsWith('--'))
        .map((node) => [node.prop.slice(2), node.value.trim()]));
}

function theme(constant, themeName, tokens) {
    return [
        `    pub const ${constant}: Self = Self {`,
        ...names.map((name) => `        ${field(name)}: ${linearColor(name, themeName, tokens)},`),
        '    };',
    ];
}

function linearColor(name, themeName, tokens) {
    const value = tokens[name];

    if (value === undefined) {
        throw new Error(`Token --${name} has no value in the ${themeName} theme.`);
    }

    const alias = value.match(/^var\(--([a-z0-9-]+)\)$/);

    if (alias) {
        return linearColor(alias[1], themeName, tokens);
    }

    const color = parseColor(value);

    if (!color) {
        throw new Error(`Token --${name} in the ${themeName} theme is not a color: ${value}.`);
    }

    const linear = toLinear(clampRgb(color));

    return `linear_color(${[linear.r, linear.g, linear.b, linear.alpha ?? 1].map(literal).join(', ')})`;
}

function field(name) {
    return name.replaceAll('-', '_');
}

function literal(channel) {
    const text = String(Math.round(channel * 1e6) / 1e6);

    return text.includes('.') ? text : `${text}.0`;
}
