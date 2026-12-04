import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { inflateSync } from 'node:zlib';

const require = createRequire(import.meta.url);
const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const assets = join(root, '..', 'reaction-lab-desktop', 'render', 'assets');
const n8ao = readFileSync(require.resolve('n8ao'), 'utf8');
const postprocessing = readFileSync(join(dirname(require.resolve('postprocessing')), 'index.js'), 'utf8');

const blueNoise = Buffer.from(match(n8ao, /BlueNoise = `([A-Za-z0-9+/=]+)`/, 'N8AO\'s blue noise'), 'base64');
const search = decodePng(dataUrl('searchImageDataURL_default'));
const area = decodePng(dataUrl('areaImageDataURL_default'));

expect(blueNoise.length === 128 * 128 * 4, 'N8AO\'s blue noise is no longer 128×128 RGBA.');
expect(search.width === 64 && search.height === 16, 'The SMAA search image is no longer 64×16.');
expect(area.width === 160 && area.height === 560, 'The SMAA area image is no longer 160×560.');

mkdirSync(assets, { recursive: true });
writeFileSync(join(assets, 'blue_noise.bin'), blueNoise);
writeFileSync(join(assets, 'smaa_search.bin'), channels(search, 1));
writeFileSync(join(assets, 'smaa_area.bin'), channels(area, 2));

console.log(`Wrote N8AO's blue noise and SMAA's search and area images to ${assets}.`);

function match(text, pattern, name) {
    const found = text.match(pattern);

    expect(found !== null, `${name} wasn't found. Update the desktop renderer first.`);

    return found[1];
}

function dataUrl(name) {
    return Buffer.from(match(postprocessing, new RegExp(`${name} = "data:image/png;base64,([A-Za-z0-9+/=]+)"`), name), 'base64');
}

function channels(image, count) {
    const output = Buffer.alloc(image.width * image.height * count);

    for (let pixel = 0; pixel < image.width * image.height; pixel++) {
        image.pixels.copy(output, pixel * count, pixel * 4, pixel * 4 + count);
    }

    return output;
}

function decodePng(file) {
    let offset = 8;
    let width = 0;
    let height = 0;
    const compressed = [];

    while (offset < file.length) {
        const length = file.readUInt32BE(offset);
        const type = file.toString('latin1', offset + 4, offset + 8);
        const data = file.subarray(offset + 8, offset + 8 + length);

        if (type === 'IHDR') {
            width = data.readUInt32BE(0);
            height = data.readUInt32BE(4);
            expect(data[8] === 8 && data[9] === 6 && data[12] === 0, 'An SMAA image is no longer 8-bit RGBA.');
        } else if (type === 'IDAT') {
            compressed.push(data);
        }

        offset += length + 12;
    }

    const rows = inflateSync(Buffer.concat(compressed));
    const stride = width * 4;
    const pixels = Buffer.alloc(stride * height);

    expect(rows.length === (stride + 1) * height, 'An SMAA image doesn\'t decode to its own size.');

    for (let row = 0; row < height; row++) {
        const filter = rows[row * (stride + 1)];
        const line = rows.subarray(row * (stride + 1) + 1, (row + 1) * (stride + 1));

        for (let column = 0; column < stride; column++) {
            const left = column >= 4 ? pixels[row * stride + column - 4] : 0;
            const up = row > 0 ? pixels[(row - 1) * stride + column] : 0;
            const upLeft = row > 0 && column >= 4 ? pixels[(row - 1) * stride + column - 4] : 0;

            pixels[row * stride + column] = (line[column] + predict(filter, left, up, upLeft)) & 0xff;
        }
    }

    return { width, height, pixels };
}

function predict(filter, left, up, upLeft) {
    switch (filter) {
        case 0: return 0;
        case 1: return left;
        case 2: return up;
        case 3: return (left + up) >> 1;
        case 4: return paeth(left, up, upLeft);
        default: throw new Error(`Unknown PNG filter ${filter}.`);
    }
}

function paeth(left, up, upLeft) {
    const estimate = left + up - upLeft;
    const toLeft = Math.abs(estimate - left);
    const toUp = Math.abs(estimate - up);
    const toUpLeft = Math.abs(estimate - upLeft);

    if (toLeft <= toUp && toLeft <= toUpLeft) {
        return left;
    }

    return toUp <= toUpLeft ? up : upLeft;
}

function expect(condition, message) {
    if (!condition) {
        throw new Error(message);
    }
}
