// figures.ts: the cost figures of ask-cost-fable.md that do not come from cost.ts. Reads saved data only; runs no model.
// usage: bun figures.ts [session store dir]   (writes figures.json and today.json beside itself)
// The session store dir holds the transcripts of my round 6 confirmers (agent-<id>.jsonl); without it only the
// reproduction's transcripts are read.
import { readFileSync, writeFileSync, readdirSync, existsSync } from "node:fs";
const HERE = import.meta.dir, R6 = HERE + "/..", EC = HERE + "/../../../..";
const J = (p: string) => JSON.parse(readFileSync(p, "utf8"));
const JL = (p: string) => readFileSync(p, "utf8").trim().split("\n").map((l) => { try { return JSON.parse(l); } catch { return null; } }).filter(Boolean);
const med = (a: number[]) => { const s = [...a].sort((x, y) => x - y), n = s.length; return n ? (n % 2 ? s[(n - 1) / 2] : (s[n / 2 - 1] + s[n / 2]) / 2) : null; };
const mean = (a: number[]) => a.reduce((x, y) => x + y, 0) / a.length;
const PRICE = { input: 4, cacheWrite: 5, cacheRead: 0.2, output: 20 }; // dollars per million tokens, Claude Opus 5.5 list price
const usd = (i: number, cw: number, cr: number, o: number) => (i * PRICE.input + cw * PRICE.cacheWrite + cr * PRICE.cacheRead + o * PRICE.output) / 1e6;

// 1 baseline by kind
const parts: any[] = J(R6 + "/t6/base/parts.json"); const byName = new Map(parts.map((p) => [p.name, p]));
const docType = (d: string) => d === "docs/project.md" ? "Project" : /^docs\/([^/]+)\/\1\.md$/.test(d) ? "Domain" : "Feature";
const bm = J(EC + "/baseline-measure.json"); const grp: Record<string, any[]> = {};
for (const r of bm.rows) { const p = byName.get(r.id); const g = (p ? p.kind : "?") + "@" + docType(r.doc); (grp[g] ??= []).push(r); }
const st = (a: number[]) => ({ n: a.length, median: med(a), mean: +mean(a).toFixed(1), max: Math.max(...a), min: Math.min(...a) });
const baselineByKind = Object.fromEntries(Object.entries(grp).map(([g, a]) => [g, { docsReopened: st(a.map((r) => r.docsReopened)), docsFlagged: st(a.map((r) => r.docsFlagged)), filesReopened: st(a.map((r) => r.filesReopened)) }]));

// 2 judge sessions: medians by layout, the fit of input tokens on packet bytes, list price
const S = JL(R6 + "/data/sessions.jsonl"); const Jg = S.filter((o: any) => o.role === "judge" && o.ok && o.usage && o.tokens);
const lay = (id: string) => { const m = id.match(/\.(S11|S1|S4|SD|L|SRC)\b/); return m ? m[1] + (/nopin/.test(id) ? ".nopin" : "") : "other"; };
const price = (o: any) => usd(o.usage.input_tokens, o.usage.cache_creation_input_tokens, o.usage.cache_read_input_tokens, o.usage.output_tokens);
const g2: Record<string, any[]> = {}; for (const o of Jg) (g2[lay(o.id)] ??= []).push(o);
const layouts = Object.fromEntries(Object.entries(g2).map(([k, a]) => [k, { n: a.length, bytes: med(a.map((o) => o.bytes || 0)), tokens: med(a.map((o) => o.tokens)), cacheWrite: med(a.map((o) => o.usage.cache_creation_input_tokens)), cacheRead: med(a.map((o) => o.usage.cache_read_input_tokens)), output: med(a.map((o) => o.usage.output_tokens)), seconds: Math.round(med(a.map((o) => o.ms))! / 1000), usd: +med(a.map(price))!.toFixed(3) }]));
const P = Jg.filter((o: any) => o.bytes > 0 && !(o.tools > 0)); const xs = P.map((o: any) => o.bytes), ys = P.map((o: any) => o.usage.input_tokens + o.usage.cache_creation_input_tokens + o.usage.cache_read_input_tokens);
const mx = mean(xs), my = mean(ys); let sxy = 0, sxx = 0, syy = 0; for (let i = 0; i < xs.length; i++) { sxy += (xs[i] - mx) * (ys[i] - my); sxx += (xs[i] - mx) ** 2; syy += (ys[i] - my) ** 2; }
const outs = P.map((o: any) => o.usage.output_tokens).sort((a: number, b: number) => a - b);
const fit = { n: xs.length, tokensPerByte: +(sxy / sxx).toFixed(4), intercept: Math.round(my - (sxy / sxx) * mx), r2: +(sxy * sxy / (sxx * syy)).toFixed(4), outputMedian: med(outs), outputP90: outs[Math.floor(outs.length * 0.9)] };
const caseSum = (c: string, re: RegExp) => { const a = Jg.filter((o: any) => re.test(o.id)); const s = (f: (o: any) => number) => a.reduce((x, o) => x + f(o), 0); return { n: a.length, bytes: s((o) => o.bytes || 0), tokens: s((o) => o.tokens), seconds: Math.round(s((o) => o.ms) / 1000), usd: +s(price).toFixed(2) }; };
const cases: any = {}; for (const c of ["pr26", "s3", "U06", "J1"]) cases[c] = { linked: caseSum(c, new RegExp("^" + c + "\\.L\\..*\\.r1$")), elevenPackets: caseSum(c, new RegExp("^" + c + "\\.S11\\.\\d+\\.pin\\.r1$")), whole: caseSum(c, new RegExp("^" + c + "\\.S1\\.")), shard: caseSum(c, new RegExp("^" + c + "\\.S4\\.")) };

// 3 per merge
const h = J(R6 + "/review-final/hist.json"); const rows = h.rows.filter((r: any) => r.changed > 0); const pct = (x: number) => +(100 * x).toFixed(1);
const links = rows.map((r: any) => r.linksReopen / r.parts), u35 = rows.map((r: any) => r.linksScopeUnion / r.parts);
const lo = rows.map((r: any) => Math.max(r.scopeNoTermsStmtOnly + (r.linksScopeUnion - r.scopeReopenChanged), r.linksReopen) / r.parts);
const hi = rows.map((r: any) => Math.min(r.parts, r.scopeNoTermsStmtOnly + r.linksReopen, r.linksScopeUnion) / r.parts);
const merge = { merges: rows.length, changedParts: { median: med(rows.map((r: any) => r.changed)), min: Math.min(...rows.map((r: any) => r.changed)), max: Math.max(...rows.map((r: any) => r.changed)) }, linksOnly: { mean: pct(mean(links)), median: pct(med(links)!) }, narrowedScopeLowerBound: { mean: pct(mean(lo)), median: pct(med(lo)!) }, narrowedScopeUpperBound: { mean: pct(mean(hi)), median: pct(med(hi)!) }, exactIn: rows.filter((r: any, i: number) => Math.abs(lo[i] - hi[i]) < 1e-9).length, scopeAsProposal: { mean: pct(mean(u35)), median: pct(med(u35)!) }, variants: h.summary.variants };

// 4 today: agent sessions, tokens by class, summed over the API responses of each transcript
function parse(path: string) { const by = new Map<string, any>(); let tools = 0, t0 = Infinity, t1 = -Infinity; const docs = new Set<string>();
  for (const ln of readFileSync(path, "utf8").split("\n")) { if (!ln) continue; let o: any; try { o = JSON.parse(ln); } catch { continue; } const ts = o.timestamp ? Date.parse(o.timestamp) : NaN; if (!isNaN(ts)) { t0 = Math.min(t0, ts); t1 = Math.max(t1, ts); } const m = o.message; if (!m || o.type !== "assistant" || !m.usage) continue; const u = m.usage; const cur = { i: u.input_tokens || 0, cw: u.cache_creation_input_tokens || 0, cr: u.cache_read_input_tokens || 0, o: u.output_tokens || 0 }; const id = m.id || o.uuid; const prev = by.get(id); if (!prev || cur.o >= prev.o) by.set(id, cur);
    if (Array.isArray(m.content)) for (const b of m.content) if (b?.type === "tool_use") { tools++; for (const mm of JSON.stringify(b.input ?? {}).matchAll(/docs\/[a-z0-9\-\/]+\.md/g)) if (!/index\.md|log\.md/.test(mm[0])) docs.add(mm[0]); } }
  const t = { responses: by.size, tools, input: 0, cacheWrite: 0, cacheRead: 0, output: 0, seconds: Math.round((t1 - t0) / 1000), documentsNamed: docs.size }; for (const v of by.values()) { t.input += v.i; t.cacheWrite += v.cw; t.cacheRead += v.cr; t.output += v.o; } return t; }
const total = (a: any[]) => { const s = (k: string) => a.reduce((x, r) => x + r[k], 0); return { sessions: a.length, toolCalls: s("tools"), input: s("input"), cacheWrite: s("cacheWrite"), cacheRead: s("cacheRead"), output: s("output"), seconds: s("seconds"), documentsNamed: a.map((r) => r.documentsNamed), usd: +usd(s("input"), s("cacheWrite"), s("cacheRead"), s("output")).toFixed(2) }; };
const today: any = { price: PRICE }; const TD = EC + "/repro/transcripts"; const tf = readdirSync(TD).filter((f) => f.endsWith(".jsonl"));
for (const copy of ["repro1", "repro2"]) today[copy] = total(tf.filter((f) => f.includes(copy)).map((f) => parse(TD + "/" + f)));
const mine: Record<string, string[]> = { "pr26 (a2c)": ["agent-ae9df0477f0319e49", "agent-ad40030af05300d0d", "agent-a1d0905a0c3efcfd2", "agent-a575bc9106003de75"], s3: ["agent-ace9c43689d7f11da", "agent-a5a3fece8d38c888a", "agent-aa29c9696a64bc0d6", "agent-a952d4153f702d957"], U06: ["agent-a8a1206f8cce32d98", "agent-ab1fd58155ab9aaf5", "agent-a92ebf40917088958", "agent-a3331d5d086423546"] };
const store = Bun.argv[2]; today.sessionStore = store ?? null; today.transcripts = mine;
if (store) for (const [k, ids] of Object.entries(mine)) { const fs = ids.map((i) => store + "/" + i + ".jsonl"); today[k] = fs.every(existsSync) ? total(fs.map(parse)) : "transcripts not found"; }
writeFileSync(HERE + "/today.json", JSON.stringify(today, null, 1));
const res = { baselineByKind, layouts, fit, cases, merge, today };
writeFileSync(HERE + "/figures.json", JSON.stringify(res, null, 1));
console.log(JSON.stringify({ fit, layouts: Object.fromEntries(Object.entries(layouts).map(([k, v]: any) => [k, [v.n, v.bytes, v.tokens, v.seconds, v.usd].join(" ")])), cases, merge, today }, null, 1));
