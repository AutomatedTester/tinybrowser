import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const dir = process.argv[2];
if (dir === undefined) {
  console.error("usage: node report.mjs RESULTS_DIR (one result-<group>-<level> directory per job)");
  process.exit(2);
}

const read = (path) => JSON.parse(readFileSync(path, "utf8"));
const signed = (n) => (n > 0 ? `+${n.toLocaleString("en-US")}` : n.toLocaleString("en-US"));
const total = (r) => r.mount + r.shot;

const rows = [];
for (const name of readdirSync(dir).sort()) {
  const match = /^result-(.+)-(2|3|s|z)$/.exec(name);
  if (match === null) continue;
  const at = (file) => join(dir, name, file);
  if (!existsSync(at("bench.json"))) {
    rows.push({ group: match[1], level: match[2], missing: true });
    continue;
  }
  rows.push({ group: match[1], level: match[2], base: read(at("base-sizes.json")), head: read(at("head-sizes.json")), bench: read(at("bench.json")) });
}

const done = rows.filter((r) => !r.missing);
if (done.length === 0) {
  console.log("No results.");
  process.exit(0);
}
const cards = Object.keys(done[0].bench.base);

console.log("## Opt-level sweep\n");
console.log(`Baseline: native ${done[0].base.native.toLocaleString("en-US")} B, wasm core gzip ${done[0].base.coreGzip.toLocaleString("en-US")} B.`);
console.log("Each cell is the variant's mount + screenshot median in ms, with the change against the baseline measured in the same job.\n");
console.log(`| Group | Level | Native Δ B | Wasm gzip Δ B | ${cards.join(" | ")} |`);
console.log(`|---|---|---|---|${cards.map(() => "---").join("|")}|`);
for (const r of rows) {
  if (r.missing) {
    console.log(`| ${r.group} | ${r.level} | failed | | ${cards.map(() => "").join(" | ")} |`);
    continue;
  }
  const cells = cards.map((card) => {
    const base = total(r.bench.base[card]);
    const head = total(r.bench.head[card]);
    const change = ((head - base) / base) * 100;
    return `${head.toFixed(1)} (${change > 0 ? "+" : ""}${change.toFixed(0)}%)`;
  });
  console.log(`| ${r.group} | ${r.level} | ${signed(r.head.native - r.base.native)} | ${signed(r.head.coreGzip - r.base.coreGzip)} | ${cells.join(" | ")} |`);
}
