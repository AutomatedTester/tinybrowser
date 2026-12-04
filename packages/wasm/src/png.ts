export interface PngClip {
  x: number;
  y: number;
  width: number;
  height: number;
}

// https://www.w3.org/TR/png/#5PNG-file-signature
const PNG_SIGNATURE = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);

// https://www.w3.org/TR/png/#D.2
const CRC_TABLE = (() => {
  const table = new Uint32Array(256);
  for (let index = 0; index < table.length; index++) {
    let value = index;
    for (let bit = 0; bit < 8; bit++) {
      value = value & 1 ? 0xedb88320 ^ (value >>> 1) : value >>> 1;
    }
    table[index] = value >>> 0;
  }
  return table;
})();

const textEncoder = new TextEncoder();

function crc32(bytes: Uint8Array): number {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    const entry = CRC_TABLE[(crc ^ byte) & 0xff];
    if (entry === undefined) throw new Error("CRC table index out of range");
    crc = (entry ^ (crc >>> 8)) >>> 0;
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function concat(parts: readonly Uint8Array[]): Uint8Array<ArrayBuffer> {
  let length = 0;
  for (const part of parts) length += part.byteLength;
  const result = new Uint8Array(length);
  let offset = 0;
  for (const part of parts) {
    result.set(part, offset);
    offset += part.byteLength;
  }
  return result;
}

function encodeChunk(type: string, data: Uint8Array): Uint8Array {
  const typeBytes = textEncoder.encode(type);
  const chunk = new Uint8Array(4 + typeBytes.byteLength + data.byteLength + 4);
  const view = new DataView(chunk.buffer);
  view.setUint32(0, data.byteLength, false);
  chunk.set(typeBytes, 4);
  chunk.set(data, 8);
  const crc = crc32(chunk.subarray(4, 8 + data.byteLength));
  view.setUint32(8 + data.byteLength, crc, false);
  return chunk;
}

// https://www.w3.org/TR/png/#11IHDR
function encodeHeader(width: number, height: number): Uint8Array {
  const header = new Uint8Array(13);
  const view = new DataView(header.buffer);
  view.setUint32(0, width, false);
  view.setUint32(4, height, false);
  header[8] = 8;
  header[9] = 6;
  header[10] = 0;
  header[11] = 0;
  header[12] = 0;
  return header;
}

async function deflate(bytes: Uint8Array<ArrayBuffer>): Promise<Uint8Array> {
  const stream = new CompressionStream("deflate");
  const streamed = new Response(stream.readable).arrayBuffer();
  const writer = stream.writable.getWriter();
  const written = (async () => {
    await writer.write(bytes);
    await writer.close();
  })();
  const [buffer] = await Promise.all([streamed, written]);
  return new Uint8Array(buffer);
}

function isPositiveSafeInteger(value: number): boolean {
  return Number.isSafeInteger(value) && value > 0;
}

export async function encodePng(
  width: number,
  height: number,
  rgba: Uint8Array,
  clip?: PngClip,
): Promise<Uint8Array<ArrayBuffer>> {
  if (!isPositiveSafeInteger(width) || !isPositiveSafeInteger(height)) {
    throw new RangeError("PNG width and height must be positive safe integers");
  }
  if (rgba.byteLength !== width * height * 4) {
    throw new RangeError(
      `RGBA byte length ${rgba.byteLength} does not match ${width}x${height}x4`,
    );
  }

  let sourceX = 0;
  let sourceY = 0;
  let cropWidth = width;
  let cropHeight = height;
  if (clip !== undefined) {
    if (
      !Number.isFinite(clip.x) ||
      !Number.isFinite(clip.y) ||
      !Number.isFinite(clip.width) ||
      !Number.isFinite(clip.height)
    ) {
      throw new RangeError("clip bounds must be finite numbers");
    }
    sourceX = Math.max(0, Math.floor(clip.x));
    sourceY = Math.max(0, Math.floor(clip.y));
    cropWidth = Math.min(width, Math.ceil(clip.x + clip.width)) - sourceX;
    cropHeight = Math.min(height, Math.ceil(clip.y + clip.height)) - sourceY;
    if (cropWidth <= 0 || cropHeight <= 0) {
      throw new RangeError("clip does not cover any pixels");
    }
  }

  const rowLength = 1 + cropWidth * 4;
  const scanlines = new Uint8Array(cropHeight * rowLength);
  for (let row = 0; row < cropHeight; row++) {
    const target = row * rowLength;
    scanlines[target] = 0;
    const source = ((sourceY + row) * width + sourceX) * 4;
    scanlines.set(rgba.subarray(source, source + cropWidth * 4), target + 1);
  }

  const compressed = await deflate(scanlines);
  return concat([
    PNG_SIGNATURE,
    encodeChunk("IHDR", encodeHeader(cropWidth, cropHeight)),
    encodeChunk("IDAT", compressed),
    encodeChunk("IEND", new Uint8Array(0)),
  ]);
}
