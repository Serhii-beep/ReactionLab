import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { Resvg } from '@resvg/resvg-js';
import pngToIco from 'png-to-ico';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const desktop = join(root, '..', 'reaction-lab-desktop');
const assets = join(desktop, 'app', 'assets');
const packaging = join(desktop, 'packaging');
const fonts = join(desktop, 'ui', 'assets', 'fonts');
const icon = readFileSync(join(assets, 'app-icon.svg'), 'utf8');

const iconSizes = [16, 20, 24, 32, 40, 48, 64, 256];
const windowIconSize = 128;
const linuxIconSize = 512;
const splash = { width: 480, height: 300, iconSize: 96 };

const render = (svg, width) =>
    new Resvg(svg, {
        fitTo: { mode: 'width', value: width },
        font: {
            fontFiles: [join(fonts, 'Inter-Regular.ttf'), join(fonts, 'Inter-SemiBold.ttf')],
            loadSystemFonts: false,
            defaultFontFamily: 'Inter',
        },
    }).render();

const windowIcon = render(icon, windowIconSize);

expect(windowIcon.pixels.length === windowIconSize * windowIconSize * 4, 'The window icon is not square RGBA.');

const splashSvg = [
    `<svg xmlns="http://www.w3.org/2000/svg" width="${splash.width}" height="${splash.height}" viewBox="0 0 ${splash.width} ${splash.height}">`,
    '<defs><linearGradient id="void" x1="0" y1="0" x2="0" y2="1">',
    '<stop offset="0" stop-color="#13161a"/><stop offset="1" stop-color="#06070a"/>',
    '</linearGradient></defs>',
    `<rect width="${splash.width}" height="${splash.height}" fill="url(#void)"/>`,
    `<image x="${(splash.width - splash.iconSize) / 2}" y="76" width="${splash.iconSize}" height="${splash.iconSize}" href="data:image/svg+xml;base64,${Buffer.from(icon).toString('base64')}"/>`,
    `<text x="${splash.width / 2}" y="214" text-anchor="middle" font-family="Inter" font-weight="600" font-size="24" fill="#f0f2f4">ReactionLab</text>`,
    '</svg>',
].join('');

mkdirSync(packaging, { recursive: true });
writeFileSync(join(assets, 'app-icon.ico'), await pngToIco(iconSizes.map((size) => render(icon, size).asPng())));
writeFileSync(join(assets, 'app-icon.rgba'), straightAlpha(windowIcon.pixels));
writeFileSync(join(packaging, 'app-icon.png'), render(icon, linuxIconSize).asPng());
writeFileSync(join(packaging, 'setup-splash.png'), render(splashSvg, splash.width).asPng());

console.log(`Wrote the app icon at ${iconSizes.join(', ')}, ${windowIconSize} and ${linuxIconSize} px, and Setup's splash.`);

function straightAlpha(premultiplied) {
    const pixels = Buffer.from(premultiplied);

    for (let index = 0; index < pixels.length; index += 4) {
        const alpha = pixels[index + 3];

        for (let channel = 0; channel < 3 && alpha > 0; channel++) {
            pixels[index + channel] = Math.min(255, Math.round((pixels[index + channel] * 255) / alpha));
        }
    }

    return pixels;
}

function expect(condition, message) {
    if (!condition) {
        throw new Error(message);
    }
}
