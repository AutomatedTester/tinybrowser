import { FONT_DATA } from "./font-data.js";

function decodeFont(encoded: string): Uint8Array {
  const binary = atob(encoded);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index += 1) {
    bytes[index] = binary.charCodeAt(index);
  }
  return bytes;
}

export function executorFonts(): Uint8Array[] {
  return FONT_DATA.map(decodeFont);
}
