import { partsOf } from "./partdiff.ts";
import { readFileSync } from "node:fs";
const docs: string[] = JSON.parse(Bun.argv[2]); const root = Bun.argv[3];
let total = 0; const per: Record<string, number> = {}; let totalNoFp = 0;
for (const d of docs) { const ps = partsOf(readFileSync(root + "/" + d, "utf8")); const s = JSON.stringify(ps); per[d] = s.length; total += s.length; }
console.log(JSON.stringify({ total, per }));
