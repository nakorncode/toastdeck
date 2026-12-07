import { readFile, writeFile } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';

const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);
const ICONDIR_SIZE = 6;
const ICONDIRENTRY_SIZE = 16;

function readPngSize(buffer, index) {
  if (buffer.length < 24 || !buffer.subarray(0, 8).equals(PNG_SIGNATURE)) {
    throw new Error(`image ${index} is not a PNG`);
  }
  const width = buffer.readUInt32BE(16);
  const height = buffer.readUInt32BE(20);
  if (width !== height) {
    throw new Error(`image ${index} is ${width}x${height}, must be square`);
  }
  if (width > 256) {
    throw new Error(`image ${index} is ${width}px, above the 256 maximum`);
  }
  return width;
}

export function buildIco(pngBuffers) {
  const images = pngBuffers.map((data, index) => ({
    data,
    size: readPngSize(data, index),
  }));
  images.sort((a, b) => a.size - b.size);

  const count = images.length;
  const header = Buffer.alloc(ICONDIR_SIZE + ICONDIRENTRY_SIZE * count);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(count, 4);

  let offset = header.length;
  images.forEach((image, i) => {
    const entry = ICONDIR_SIZE + ICONDIRENTRY_SIZE * i;
    const dimByte = image.size === 256 ? 0 : image.size;
    header.writeUInt8(dimByte, entry);
    header.writeUInt8(dimByte, entry + 1);
    header.writeUInt8(0, entry + 2);
    header.writeUInt8(0, entry + 3);
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(image.data.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += image.data.length;
  });

  return Buffer.concat([header, ...images.map((image) => image.data)]);
}

async function main(argv) {
  const [outPath, ...inPaths] = argv;
  if (!outPath || inPaths.length < 2) {
    process.stderr.write('usage: node scripts/make-ico.mjs <out.ico> <a.png> <b.png> ...\n');
    process.exitCode = 2;
    return;
  }
  const buffers = [];
  for (const path of inPaths) {
    buffers.push(await readFile(path));
  }
  await writeFile(outPath, buildIco(buffers));
  process.stdout.write(`wrote ${outPath} with ${buffers.length} images\n`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main(process.argv.slice(2)).catch((err) => {
    process.stderr.write(`${err.message}\n`);
    process.exitCode = 1;
  });
}
