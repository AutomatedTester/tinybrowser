import { describe, expect, test } from "bun:test";

import { mapKeyToWebDriver, parseKeyChord } from "../src/playwright-keys";
import { encodePng } from "../src/png";

const PNG_SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];

interface Chunk {
  type: string;
  data: Uint8Array<ArrayBuffer>;
  raw: Uint8Array<ArrayBuffer>;
  crc: number;
}

function crc32(bytes: Uint8Array): number {
  let crc = 0xffffffff;
  for (const byte of bytes) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit++) {
      crc = crc & 1 ? 0xedb88320 ^ (crc >>> 1) : crc >>> 1;
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function readChunks(png: Uint8Array<ArrayBuffer>): Chunk[] {
  expect(Array.from(png.subarray(0, 8))).toEqual(PNG_SIGNATURE);
  const view = new DataView(png.buffer, png.byteOffset, png.byteLength);
  const chunks: Chunk[] = [];
  let offset = 8;
  while (offset < png.byteLength) {
    const length = view.getUint32(offset, false);
    const type = new TextDecoder().decode(png.subarray(offset + 4, offset + 8));
    const data = png.subarray(offset + 8, offset + 8 + length);
    const raw = png.subarray(offset + 4, offset + 8 + length);
    const crc = view.getUint32(offset + 8 + length, false);
    chunks.push({ type, data, raw, crc });
    offset += 12 + length;
  }
  expect(offset).toBe(png.byteLength);
  return chunks;
}

function findChunk(chunks: Chunk[], type: string): Chunk {
  const found = chunks.find((chunk) => chunk.type === type);
  if (found === undefined) throw new Error(`missing ${type} chunk`);
  return found;
}

async function inflate(bytes: Uint8Array<ArrayBuffer>): Promise<Uint8Array> {
  const stream = new DecompressionStream("deflate");
  const streamed = new Response(stream.readable).arrayBuffer();
  const writer = stream.writable.getWriter();
  const written = (async () => {
    await writer.write(bytes);
    await writer.close();
  })();
  const [buffer] = await Promise.all([streamed, written]);
  return new Uint8Array(buffer);
}

function decodeScanlines(
  raw: Uint8Array,
  width: number,
  height: number,
): Uint8Array {
  const rowLength = 1 + width * 4;
  if (raw.byteLength !== height * rowLength) {
    throw new Error(
      `unexpected scanline length ${raw.byteLength} for ${width}x${height}`,
    );
  }
  const pixels = new Uint8Array(width * height * 4);
  for (let row = 0; row < height; row++) {
    const start = row * rowLength;
    if (raw[start] !== 0) throw new Error("expected filter type 0");
    pixels.set(raw.subarray(start + 1, start + rowLength), row * width * 4);
  }
  return pixels;
}

async function decodePng(
  png: Uint8Array<ArrayBuffer>,
): Promise<{ width: number; height: number; pixels: Uint8Array }> {
  const chunks = readChunks(png);
  const header = findChunk(chunks, "IHDR").data;
  const view = new DataView(
    header.buffer,
    header.byteOffset,
    header.byteLength,
  );
  const width = view.getUint32(0, false);
  const height = view.getUint32(4, false);
  const idat = findChunk(chunks, "IDAT").data;
  return { width, height, pixels: decodeScanlines(await inflate(idat), width, height) };
}

function makeImage(width: number, height: number): Uint8Array {
  const rgba = new Uint8Array(width * height * 4);
  for (let index = 0; index < rgba.length; index++) {
    rgba[index] = (index * 7 + 13) & 0xff;
  }
  return rgba;
}

function crop(
  rgba: Uint8Array,
  width: number,
  x: number,
  y: number,
  cropWidth: number,
  cropHeight: number,
): Uint8Array {
  const result = new Uint8Array(cropWidth * cropHeight * 4);
  for (let row = 0; row < cropHeight; row++) {
    const start = ((y + row) * width + x) * 4;
    result.set(
      rgba.subarray(start, start + cropWidth * 4),
      row * cropWidth * 4,
    );
  }
  return result;
}

describe("encodePng", () => {
  test("writes a valid PNG that restores the exact RGBA pixels", async () => {
    const width = 5;
    const height = 3;
    const rgba = makeImage(width, height);
    const png = await encodePng(width, height, rgba);
    const chunks = readChunks(png);

    expect(chunks.map((chunk) => chunk.type)).toEqual([
      "IHDR",
      "IDAT",
      "IEND",
    ]);
    for (const chunk of chunks) {
      expect(chunk.crc).toBe(crc32(chunk.raw));
    }

    const header = findChunk(chunks, "IHDR").data;
    const view = new DataView(
      header.buffer,
      header.byteOffset,
      header.byteLength,
    );
    expect(header.byteLength).toBe(13);
    expect(view.getUint32(0, false)).toBe(width);
    expect(view.getUint32(4, false)).toBe(height);
    expect(header[8]).toBe(8);
    expect(header[9]).toBe(6);
    expect(header[10]).toBe(0);
    expect(header[11]).toBe(0);
    expect(header[12]).toBe(0);
    expect(findChunk(chunks, "IEND").data.byteLength).toBe(0);

    const idat = findChunk(chunks, "IDAT").data;
    expect(idat[0]! & 0x0f).toBe(8);
    expect(((idat[0]! << 8) + idat[1]!) % 31).toBe(0);

    const inflated = await inflate(idat);
    expect(Array.from(decodeScanlines(inflated, width, height))).toEqual(
      Array.from(rgba),
    );
  });

  test("crops to the requested sub-rectangle", async () => {
    const width = 4;
    const height = 3;
    const rgba = makeImage(width, height);
    const png = await encodePng(width, height, rgba, {
      x: 1,
      y: 1,
      width: 2,
      height: 2,
    });
    const decoded = await decodePng(png);
    expect(decoded.width).toBe(2);
    expect(decoded.height).toBe(2);
    expect(Array.from(decoded.pixels)).toEqual(
      Array.from(crop(rgba, width, 1, 1, 2, 2)),
    );
  });

  test("clamps clip edges against the source bounds", async () => {
    const width = 3;
    const height = 2;
    const rgba = makeImage(width, height);

    const full = await decodePng(
      await encodePng(width, height, rgba, {
        x: -2,
        y: -1,
        width: 10,
        height: 10,
      }),
    );
    expect(full.width).toBe(width);
    expect(full.height).toBe(height);
    expect(Array.from(full.pixels)).toEqual(Array.from(rgba));

    const corner = await decodePng(
      await encodePng(width, height, rgba, {
        x: 2,
        y: 1,
        width: 10,
        height: 10,
      }),
    );
    expect(corner.width).toBe(1);
    expect(corner.height).toBe(1);
    expect(Array.from(corner.pixels)).toEqual(
      Array.from(crop(rgba, width, 2, 1, 1, 1)),
    );
  });

  test("floors the clip origin and ceils the clip edge", async () => {
    const width = 4;
    const height = 4;
    const rgba = makeImage(width, height);
    const decoded = await decodePng(
      await encodePng(width, height, rgba, {
        x: 0.5,
        y: 0.9,
        width: 1.2,
        height: 0.5,
      }),
    );
    expect(decoded.width).toBe(2);
    expect(decoded.height).toBe(2);
    expect(Array.from(decoded.pixels)).toEqual(
      Array.from(crop(rgba, width, 0, 0, 2, 2)),
    );
  });

  test("round-trips a larger image without stalling the stream", async () => {
    const width = 256;
    const height = 256;
    const rgba = makeImage(width, height);
    const decoded = await decodePng(await encodePng(width, height, rgba));
    expect(decoded.width).toBe(width);
    expect(decoded.height).toBe(height);
    expect(decoded.pixels).toEqual(rgba);
  });

  test("rejects empty and out-of-bounds clips", async () => {
    const width = 3;
    const height = 3;
    const rgba = makeImage(width, height);

    await expect(
      encodePng(width, height, rgba, { x: 0, y: 0, width: 0, height: 1 }),
    ).rejects.toThrow(RangeError);
    await expect(
      encodePng(width, height, rgba, { x: 0, y: 0, width: 1, height: 0 }),
    ).rejects.toThrow(RangeError);
    await expect(
      encodePng(width, height, rgba, { x: 0, y: 0, width: -1, height: 1 }),
    ).rejects.toThrow(RangeError);
    await expect(
      encodePng(width, height, rgba, { x: 3, y: 0, width: 5, height: 5 }),
    ).rejects.toThrow(RangeError);
    await expect(
      encodePng(width, height, rgba, { x: -10, y: -10, width: 5, height: 5 }),
    ).rejects.toThrow(RangeError);
    await expect(
      encodePng(width, height, rgba, {
        x: Number.NaN,
        y: 0,
        width: 1,
        height: 1,
      }),
    ).rejects.toThrow(RangeError);
  });

  test("rejects invalid dimensions and pixel buffers", async () => {
    const rgba = new Uint8Array(16);

    await expect(encodePng(0, 1, rgba)).rejects.toThrow(RangeError);
    await expect(encodePng(1, 0, rgba)).rejects.toThrow(RangeError);
    await expect(encodePng(-1, 1, rgba)).rejects.toThrow(RangeError);
    await expect(encodePng(1.5, 1, rgba)).rejects.toThrow(RangeError);
    await expect(encodePng(Number.NaN, 1, rgba)).rejects.toThrow(RangeError);
    await expect(encodePng(Number.POSITIVE_INFINITY, 1, rgba)).rejects.toThrow(
      RangeError,
    );
    await expect(encodePng(2, 2, new Uint8Array(15))).rejects.toThrow(
      RangeError,
    );
    await expect(encodePng(2, 2, new Uint8Array(17))).rejects.toThrow(
      RangeError,
    );
  });
});

describe("mapKeyToWebDriver", () => {
  test("maps named keys to WebDriver codepoints", () => {
    const cases: Array<[string, string]> = [
      ["Backspace", "\uE003"],
      ["Tab", "\uE004"],
      ["Clear", "\uE005"],
      ["Enter", "\uE006"],
      ["Return", "\uE006"],
      ["Shift", "\uE008"],
      ["ShiftLeft", "\uE008"],
      ["ShiftRight", "\uE008"],
      ["Control", "\uE009"],
      ["ControlLeft", "\uE009"],
      ["ControlRight", "\uE009"],
      ["ControlOrMeta", "\uE009"],
      ["Alt", "\uE00A"],
      ["AltLeft", "\uE00A"],
      ["AltRight", "\uE00A"],
      ["Pause", "\uE00B"],
      ["Escape", "\uE00C"],
      ["Space", "\uE00D"],
      ["PageUp", "\uE00E"],
      ["PageDown", "\uE00F"],
      ["End", "\uE010"],
      ["Home", "\uE011"],
      ["ArrowLeft", "\uE012"],
      ["ArrowUp", "\uE013"],
      ["ArrowRight", "\uE014"],
      ["ArrowDown", "\uE015"],
      ["Insert", "\uE016"],
      ["Delete", "\uE017"],
      ["F1", "\uE031"],
      ["F2", "\uE032"],
      ["F3", "\uE033"],
      ["F4", "\uE034"],
      ["F5", "\uE035"],
      ["F6", "\uE036"],
      ["F7", "\uE037"],
      ["F8", "\uE038"],
      ["F9", "\uE039"],
      ["F10", "\uE03A"],
      ["F11", "\uE03B"],
      ["F12", "\uE03C"],
      ["Meta", "\uE03D"],
      ["MetaLeft", "\uE03D"],
      ["MetaRight", "\uE03D"],
    ];
    for (const [name, codepoint] of cases) {
      expect(mapKeyToWebDriver(name)).toBe(codepoint);
    }
  });

  test("passes single code points through unchanged", () => {
    for (const key of ["a", "A", "1", "+", "é", "😀", " "]) {
      expect(mapKeyToWebDriver(key)).toBe(key);
    }
  });

  test("rejects unknown multi-character names", () => {
    expect(() => mapKeyToWebDriver("Foobar")).toThrow(Error);
    expect(() => mapKeyToWebDriver("")).toThrow(Error);
    expect(() => mapKeyToWebDriver("enter")).toThrow(Error);
  });
});

describe("parseKeyChord", () => {
  test("parses single keys", () => {
    expect(parseKeyChord("Enter")).toEqual({ modifiers: [], key: "\uE006" });
    expect(parseKeyChord("Tab")).toEqual({ modifiers: [], key: "\uE004" });
    expect(parseKeyChord("Backspace")).toEqual({
      modifiers: [],
      key: "\uE003",
    });
    expect(parseKeyChord("ArrowLeft")).toEqual({
      modifiers: [],
      key: "\uE012",
    });
    expect(parseKeyChord("a")).toEqual({ modifiers: [], key: "a" });
    expect(parseKeyChord("+")).toEqual({ modifiers: [], key: "+" });
    expect(parseKeyChord("é")).toEqual({ modifiers: [], key: "é" });
  });

  test("parses modifier chords", () => {
    expect(parseKeyChord("Shift+Tab")).toEqual({
      modifiers: ["\uE008"],
      key: "\uE004",
    });
    expect(parseKeyChord("Control+Shift+ArrowLeft")).toEqual({
      modifiers: ["\uE009", "\uE008"],
      key: "\uE012",
    });
    expect(parseKeyChord("Alt+PageDown")).toEqual({
      modifiers: ["\uE00A"],
      key: "\uE00F",
    });
    expect(parseKeyChord("Meta+Delete")).toEqual({
      modifiers: ["\uE03D"],
      key: "\uE017",
    });
    expect(parseKeyChord("ControlOrMeta+a")).toEqual({
      modifiers: ["\uE009"],
      key: "a",
    });
    expect(parseKeyChord("Control++")).toEqual({
      modifiers: ["\uE009"],
      key: "+",
    });
    expect(parseKeyChord("Shift+Control++")).toEqual({
      modifiers: ["\uE008", "\uE009"],
      key: "+",
    });
  });

  test("rejects invalid modifiers, keys, and empty chords", () => {
    expect(() => parseKeyChord("")).toThrow(Error);
    expect(() => parseKeyChord("Hyper+Tab")).toThrow(/unknown key modifier/);
    expect(() => parseKeyChord("a+b")).toThrow(/unknown key modifier/);
    expect(() => parseKeyChord("Shift+Foobar")).toThrow(/unknown Playwright key/);
    expect(() => parseKeyChord("Shift+")).toThrow(/missing a key/);
  });
});
