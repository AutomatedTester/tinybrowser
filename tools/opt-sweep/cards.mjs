import { deflateSync } from "node:zlib";

function crcTable() {
  const table = new Uint32Array(256);
  for (let n = 0; n < 256; n++) {
    let c = n;
    for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
    table[n] = c >>> 0;
  }
  return table;
}

const CRC = crcTable();

function crc32(bytes) {
  let c = 0xffffffff;
  for (const b of bytes) c = CRC[(c ^ b) & 255] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(data.length);
  const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(body));
  return Buffer.concat([length, body, crc]);
}

function avatarPng() {
  const size = 256;
  const stride = size * 3 + 1;
  const raw = Buffer.alloc(stride * size);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const o = y * stride + 1 + x * 3;
      const wave = (Math.sin(x / 9) * Math.cos(y / 13) + 1) * 60;
      raw[o] = x ^ y;
      raw[o + 1] = ((x * y) / 256 + wave) & 255;
      raw[o + 2] = (255 - y + wave) & 255;
    }
  }
  const header = Buffer.alloc(13);
  header.writeUInt32BE(size, 0);
  header.writeUInt32BE(size, 4);
  header[8] = 8;
  header[9] = 2;
  return Buffer.concat([
    Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
    chunk("IHDR", header),
    chunk("IDAT", deflateSync(raw)),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

const AVATAR = avatarPng().toString("base64");

const WORDS =
  "Edge rendering keeps social cards fresh without a build step while every request mutates the title the counters and the author line so no engine can cache a previous frame and the layout has to wrap again from scratch".split(
    " ",
  );

function page(css, body) {
  return `<!doctype html><html><head><style>html,body{margin:0}body{width:1200px;height:630px;display:flex;font-family:Geist;color:#fff;background:#0b1020}${css}</style></head><body>${body}</body></html>`;
}

function gradient(n, shadow) {
  return page(
    `.card{margin:48px;flex:1;display:flex;flex-direction:column;justify-content:space-between;padding:56px;border-radius:32px;background:linear-gradient(135deg,#1e3a8a,#7c3aed);${shadow ? "box-shadow:0 20px 60px rgba(0,0,0,.5)" : ""}}h1{font-size:64px;line-height:1.1;margin:0}.meta{display:flex;justify-content:space-between;font-size:28px;opacity:.85}`,
    `<div class="card"><h1>Shipping a tiny browser to the edge, iteration ${n}</h1><div class="meta"><span>tinybrowser blog</span><span>${n} views</span></div></div>`,
  );
}

function canvas(n) {
  return `<!doctype html><html><head><style>html,body{margin:0}body{width:1200px;height:630px;background:#0b1020}</style></head><body><canvas id="c" width="1200" height="630"></canvas><script>
const c = document.getElementById("c").getContext("2d");
const g = c.createLinearGradient(0, 0, 1200, 630); g.addColorStop(0, "#1e3a8a"); g.addColorStop(1, "#7c3aed");
c.fillStyle = g; c.fillRect(0, 0, 1200, 630);
let s = ${n} + 1; const r = () => (s = (s * 16807) % 2147483647) / 2147483647;
c.lineWidth = 3; c.strokeStyle = "#67e8f9"; c.beginPath(); c.moveTo(60, 500);
for (let i = 0; i <= 60; i++) c.lineTo(60 + i * 18, 500 - r() * 260); c.stroke();
for (let i = 0; i < 300; i++) { c.fillStyle = "rgba(255,255,255," + (r() * 0.3).toFixed(2) + ")"; c.beginPath(); c.arc(r() * 1200, r() * 630, 2 + r() * 18, 0, 6.283); c.fill(); }
c.fillStyle = "#fff"; c.font = "64px Geist"; c.fillText("Canvas card ${n}", 60, 120);
</script></body></html>`;
}

function script(n) {
  return `<!doctype html><html><head><style>html,body{margin:0}body{width:1200px;height:630px;display:flex;flex-direction:column;padding:48px;box-sizing:border-box;font-family:Geist;background:#0b1020;color:#fff}h1{margin:0;font-size:120px;line-height:1.1;overflow:hidden;max-height:280px}ul{display:flex;flex-wrap:wrap;gap:6px;padding:0;list-style:none}li{font-size:14px;padding:2px 6px;background:#1f2937;border-radius:4px}</style></head><body><h1 id="t">An auto-fitted title that must shrink until it fits inside two lines, build ${n}</h1><ul id="l"></ul><script>
const t = document.getElementById("t"); let size = 120;
while (t.scrollHeight > t.clientHeight && size > 10) { size -= 2; t.style.fontSize = size + "px"; }
const data = []; for (let i = 0; i < 4000; i++) data.push({ k: "tag" + ((i * 7919 + ${n}) % 997), v: i });
data.sort((a, b) => a.k < b.k ? -1 : a.k > b.k ? 1 : a.v - b.v);
const seen = new Map(); for (const d of data) seen.set(d.k, (seen.get(d.k) || 0) + 1);
const top = [...seen].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1)).slice(0, 80);
const l = document.getElementById("l"); for (const [k, c] of top) { const li = document.createElement("li"); li.textContent = k + " ×" + c; l.appendChild(li); }
</script></body></html>`;
}

export const CARDS = {
  text: (n) =>
    page(
      `.c{display:flex;flex-direction:column;justify-content:space-between;padding:72px;flex:1}h1{font-size:68px;line-height:1.1;margin:0}.m{display:flex;justify-content:space-between;font-size:28px;color:#9aa3b2}`,
      `<div class="c"><h1>Release notes for build ${n}: faster layout and smaller bundles</h1><div class="m"><span>Ada Lovelace</span><span>Dec ${(n % 28) + 1}, 2026</span></div></div>`,
    ),
  gradient: (n) => gradient(n, false),
  shadow: (n) => gradient(n, true),
  avatar: (n) =>
    page(
      `.c{display:flex;align-items:center;gap:56px;padding:80px;flex:1;background:#111827}img{width:240px;height:240px;border-radius:50%;object-fit:cover;border:6px solid #38bdf8}.r{display:flex;flex-direction:column;gap:20px;flex:1}h1{font-size:60px;margin:0}p{font-size:28px;margin:0;color:#cbd5e1}.s{display:flex;gap:48px}.s div{display:flex;flex-direction:column;font-size:24px;color:#94a3b8}.s b{font-size:44px;color:#fff;font-weight:400}`,
      `<div class="c"><img src="data:image/png;base64,${AVATAR}"><div class="r"><h1>@builder${n}</h1><p>Writes small browsers and big benchmarks. Request ${n}.</p><div class="s"><div><b>${n * 7}</b>posts</div><div><b>${n * 31}</b>followers</div><div><b>${n % 97}</b>following</div></div></div></div>`,
    ),
  svg: (n) =>
    page(
      `.c{position:relative;display:flex;flex-direction:column;gap:28px;padding:80px;flex:1;border:1px solid #1f2937}svg{position:absolute;left:0;top:0}.p{display:flex;align-self:flex-start;padding:8px 20px;border-radius:999px;background:#164e63;color:#67e8f9;font-size:24px}h1{font-size:60px;margin:0}p{font-size:30px;margin:0;color:#94a3b8;line-height:1.4}`,
      `<div class="c"><svg width="1200" height="630"><defs><pattern id="d" width="24" height="24" patternUnits="userSpaceOnUse"><circle cx="2" cy="2" r="1.5" fill="#1f2937"/></pattern></defs><rect width="1200" height="630" fill="url(#d)"/></svg><span class="p">v0.${n}.0</span><h1>Changelog ${n}</h1><p>${WORDS.slice(0, 30).join(" ")} ${n}.</p></div>`,
    ),
  long: (n) =>
    page(
      `.c{display:flex;flex-direction:column;gap:20px;padding:56px;flex:1}h1{font-size:44px;margin:0}p{font-size:22px;line-height:1.45;margin:0;color:#cbd5e1}`,
      `<div class="c"><h1>Long read ${n}</h1><p>${[...WORDS, ...WORDS, ...WORDS].slice(0, 110).join(" ")} ${n}.</p><p>${WORDS.slice(0, 40).reverse().join(" ")}.</p></div>`,
    ),
  canvas,
  script,
};
