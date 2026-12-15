import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { applyEdits, base, bundleParts, byKey, changeSet, csKeys, isItem, lineMap, show, trimBlank } from "./lib.ts";
import type { Edit, Part } from "./lib.ts";

export const PRODUCERS = ["opus", "codex"] as const;
export type Producer = (typeof PRODUCERS)[number];
export type How = "report" | "candidate" | "linked" | "weak";
export type ReplyFile = { producer: Producer; file: string; path: string; kind: "scan" | "linked" | "closing" | "source"; id: string; packet: string; unit: string; layout?: string; variant?: string; set?: string; run: number };
export type Naming = { producer: Producer; build: string; packet: string; file: string; key: string; kind: string; title: string; how: How; relation: string; why: string; quote?: string };
export type Read = { reply: ReplyFile; ok: boolean; error?: string; value?: any; namings: Naming[]; unknown: string[]; uncovered: string[]; own: any[] };
export type BuildCase = { id: string; edits: Edit[]; base?: Edit[] };
export type Info = { id: string; case: string; family: string; kind: string; class: string; view: "a" | "b" | null; nClaims?: number; source?: boolean };

export function parseArgs(required: string[], usage: string) {
  const a = Bun.argv.slice(2); const o: Record<string, string> = {};
  for (let i = 0; i < a.length; i++) {
    if (!a[i].startsWith("--") || i + 1 >= a.length) { console.error("usage: " + usage); process.exit(2); }
    o[a[i].slice(2)] = a[++i];
  }
  const miss = required.filter((r) => !(r in o));
  if (miss.length) { console.error("missing --" + miss.join(", --") + "\nusage: " + usage); process.exit(2); }
  return o;
}

export function extractJson(text: string): { ok: true; value: any } | { ok: false; error: string } {
  const i = text.search(/[{[]/);
  if (i < 0) return { ok: false, error: "no { or [ in the reply" };
  const close = text[i] === "{" ? "}" : "]";
  const j = text.lastIndexOf(close);
  let first = "no closing " + close;
  if (j > i) { try { return { ok: true, value: JSON.parse(text.slice(i, j + 1)) }; } catch (e) { first = String((e as Error).message ?? e); } }
  let depth = 0, inStr = false, esc = false;
  for (let k = i; k < text.length; k++) {
    const ch = text[k];
    if (inStr) { if (esc) esc = false; else if (ch === "\\") esc = true; else if (ch === '"') inStr = false; continue; }
    if (ch === '"') inStr = true;
    else if (ch === "{" || ch === "[") depth++;
    else if (ch === "}" || ch === "]") { depth--; if (depth === 0) { try { return { ok: true, value: JSON.parse(text.slice(i, k + 1)) }; } catch { break; } } }
  }
  return { ok: false, error: first };
}

export function readObject(text: string): { ok: true; value: any } | { ok: false; error: string } {
  let r = extractJson(text);
  const b = text.indexOf("{");
  if (b > 0 && (!r.ok || !r.value || typeof r.value !== "object" || (Array.isArray(r.value) && !(r.value.length === 1 && r.value[0] && typeof r.value[0] === "object")))) { const q = extractJson(text.slice(b)); if (q.ok) r = q; }
  if (!r.ok) return r;
  let v = r.value;
  if (Array.isArray(v) && v.length === 1 && v[0] && typeof v[0] === "object" && !Array.isArray(v[0])) v = v[0];
  if (!v || typeof v !== "object" || Array.isArray(v)) return { ok: false, error: "the JSON is not one object" };
  return { ok: true, value: v };
}

const SCAN = /^(.+)\.(S11|S4|SD|S1)\.(\d+)\.(pin|nopin)\.r(\d+)\.txt$/;
const LINKED = /^(.+)\.L\.(\d+)\.r(\d+)\.txt$/;
const CLOSING = /^(.+)\.C\.(opus|codex|both)\.r(\d+)\.txt$/;
const SOURCE = /^(.+)\.SRC\.(\d+)\.r(\d+)\.txt$/;
export function listReplies(out: string): { replies: ReplyFile[]; unknown: string[]; skipped: string[] } {
  const replies: ReplyFile[] = []; const unknown: string[] = []; const skipped: string[] = [];
  for (const producer of PRODUCERS) {
    const d = join(out, producer); if (!existsSync(d)) continue;
    for (const file of readdirSync(d).sort()) {
      const path = join(d, file); if (!statSync(path).isFile()) continue;
      if (file.endsWith(".log") || file.startsWith("EF.")) { skipped.push(producer + "/" + file); continue; }
      let m = file.match(SCAN);
      if (m) { replies.push({ producer, file, path, kind: "scan", id: m[1], layout: m[2], variant: m[4], run: Number(m[5]), unit: m[1] + "." + m[2] + "." + m[3], packet: m[1] + "." + m[2] + "." + m[3] + "." + m[4] }); continue; }
      m = file.match(SOURCE);
      if (m) { replies.push({ producer, file, path, kind: "source", id: m[1], run: Number(m[3]), unit: m[1] + ".SRC." + m[2], packet: m[1] + ".SRC." + m[2] }); continue; }
      m = file.match(LINKED);
      if (m) { replies.push({ producer, file, path, kind: "linked", id: m[1], run: Number(m[3]), unit: m[1] + ".L." + m[2], packet: m[1] + ".L." + m[2] }); continue; }
      m = file.match(CLOSING);
      if (m) { replies.push({ producer, file, path, kind: "closing", id: m[1], set: m[2], run: Number(m[3]), unit: m[1] + ".C." + m[2], packet: m[1] + ".C." + m[2] }); continue; }
      unknown.push(producer + "/" + file);
    }
  }
  return { replies, unknown, skipped };
}

const mapCache = new Map<string, any>();
export function loadMap(maps: string, name: string) {
  const p = join(maps, name + ".json");
  if (!mapCache.has(p)) mapCache.set(p, existsSync(p) ? JSON.parse(readFileSync(p, "utf8")) : null);
  return mapCache.get(p);
}
export function unitHandles(maps: string, r: ReplyFile): Record<string, any> | null {
  const m = loadMap(maps, r.kind === "linked" ? r.id + ".L" : r.kind === "source" ? r.id + ".SRC" : r.id);
  return m?.units?.[r.unit]?.handles ?? null;
}
function lookup(handles: Record<string, any>, h: unknown): string | null {
  if (typeof h !== "string" && typeof h !== "number") return null;
  const s = String(h).trim().toUpperCase();
  if (s in handles) return s;
  const m = s.match(/^([A-Z]+)0*(\d+)$/); if (!m) return null;
  return Object.keys(handles).find((k) => { const q = k.match(/^([A-Z]+)0*(\d+)$/); return !!q && q[1] === m[1] && Number(q[2]) === Number(m[2]); }) ?? null;
}
const yes = (v: unknown) => v === true || v === "true";
const no = (v: unknown) => v === false || v === "false";
const str = (v: unknown) => (v === undefined || v === null ? "" : typeof v === "string" ? v : JSON.stringify(v));
const arr = (v: unknown): any[] => (Array.isArray(v) ? v : []);

export function readReply(maps: string, r: ReplyFile): Read {
  const res: Read = { reply: r, ok: false, namings: [], unknown: [], uncovered: [], own: [] };
  const text = readFileSync(r.path, "utf8");
  if (!text.trim()) { res.error = "empty file (" + statSync(r.path).size + " bytes)"; return res; }
  const p = readObject(text);
  if (!p.ok) { res.error = p.error; return res; }
  if ("error" in p.value && !["reports", "candidates", "uncovered", "rests", "referrers", "own", "parts"].some((f) => f in p.value)) { res.error = "error object in place of an answer"; return res; }
  res.value = p.value;
  if (r.kind === "closing") { res.ok = true; return res; }
  const handles = unitHandles(maps, r);
  if (!handles) { res.error = "no map entry for packet " + r.unit; return res; }
  res.ok = true;
  const v = p.value;
  const add = (h: unknown, how: How, relation: string, why: string, quote?: string) => {
    const k = lookup(handles, h); if (!k) { res.unknown.push(str(h)); return; }
    const e = handles[k];
    res.namings.push({ producer: r.producer, build: r.id, packet: r.packet, file: r.file, key: e.key, kind: e.kind, title: e.title ?? "", how, relation, why, ...(quote ? { quote } : {}) });
  };
  if (r.kind === "scan") {
    for (const x of arr(v.reports)) add(x?.handle, "report", str(x?.relation), str(x?.why), str(x?.quote));
    const reported = new Set(res.namings.map((n) => n.key));
    for (const x of arr(v.candidates)) if (yes(x?.touched)) { const k = lookup(handles, x?.handle); if (!k || !reported.has(handles[k].key)) add(x?.handle, "candidate", "", ""); }
    res.uncovered = arr(v.uncovered).map(str);
  } else if (r.kind === "source") {
    for (const x of arr(v.parts)) if (no(x?.holds)) add(x?.handle, "linked", "does not hold", str(x?.why));
  } else {
    for (const g of ["rests", "referrers"]) for (const x of arr(v[g])) {
      if (no(x?.holds)) add(x?.handle, "linked", "does not hold", str(x?.why));
      else if (yes(x?.holds) && x?.effect === "changed") add(x?.handle, "weak", "effect only", str(x?.why));
    }
    res.own = arr(v.own);
  }
  return res;
}

export function rulingsText() {
  const r2 = base().parts.find((p) => isItem(p) && p.name.startsWith("1cffc6ad"));
  if (r2 && !/\bsetting\b/.test(r2.text)) throw new Error("R2: item 1cffc6ad does not hold the word setting");
  return [
    "# Recorded rulings", "",
    "These points were settled before this change. Do not report what they cover.",
    "- R1. Where two requirements can apply to one run of a command with different exit statuses and neither excludes the other's case, that is a known open point of the specification as it stood before the change. Report such a pair only if this change creates the overlap or removes an exclusion that covered it.",
    ...(r2 ? ['- R2. The word "setting" in the requirement "' + r2.title + '" (1cffc6ad) is accepted as it stands.'] : []),
  ].join("\n");
}

export function caseState(c: BuildCase) {
  const B0 = base();
  const pre = c.base ? applyEdits(B0.texts, c.base) : { texts: B0.texts, sources: {} };
  const post = applyEdits(pre.texts, c.edits, pre.sources);
  const bp = c.base ? bundleParts(pre.texts) : B0.parts; const ap = bundleParts(post.texts);
  const cs = changeSet(bp, ap); const ks = csKeys(cs);
  const bk = byKey(bp), ak = byKey(ap); const lb = lineMap(pre.texts, bp), la = lineMap(post.texts, ap);
  const order = [...ks].map((k) => { const p = (ak.get(k) ?? bk.get(k))!; return { k, doc: p.doc, line: ak.has(k) ? la.get(k)! : lb.get(k)! }; })
    .sort((x, y) => (x.doc < y.doc ? -1 : x.doc > y.doc ? 1 : x.line - y.line));
  const blocks = (level: number) => {
    const h = "#".repeat(level); let s = "";
    for (const { k } of order) { const b = bk.get(k), a = ak.get(k); s += h + " Changed part: " + show((a ?? b)!) + "\n\n" + h + "# Before\n\n" + (b ? trimBlank(b.text) : "(new part)") + "\n\n" + h + "# After\n\n" + (a ? trimBlank(a.text) : "(removed)") + "\n\n"; }
    return s;
  };
  return { change: "# The change\n\n" + blocks(2), blocks, ap, ak, ks };
}

export function loadCases(path: string): Map<string, BuildCase> {
  const cs: BuildCase[] = JSON.parse(readFileSync(path, "utf8"));
  return new Map(cs.map((c) => [c.id, c] as [string, BuildCase]));
}

export function label(n: Naming) { return n.how === "candidate" ? "touched" : n.relation || "(no relation given)"; }
export function reasonOf(n: Naming) { return n.why.trim() || "(no reason given)"; }

type KeyClaim = { n: number | string; part: string; relation?: string; claim?: string; with?: string[] };
type KeyCase = { id: string; kind?: string; class?: string; claims?: KeyClaim[]; decoys?: { n?: number | string; part: string; why?: string }[] };

function main() {
  const o = parseArgs(["out", "maps", "key", "caseinfo", "to"], "bun score.ts --out <out dir> --maps <maps dir> --key <key dir> --caseinfo <caseinfo.json> [--keycheck <dir>] [--layout S11] [--variant pin] [--run 1] --to <result.json>");
  const layout = o.layout ?? "S11", variant = o.variant ?? "pin", run = Number(o.run ?? "1");
  const info: Info[] = JSON.parse(readFileSync(o.caseinfo, "utf8"));
  const { replies, unknown: unknownFiles, skipped: skippedFiles } = listReplies(o.out);
  const reads = new Map<string, Read>();
  const readOf = (r: ReplyFile) => { if (!reads.has(r.path)) reads.set(r.path, readReply(o.maps, r)); return reads.get(r.path)!; };

  const checks = new Map<string, { producer: string; file: string; value: any }[]>(); const checkFailures: any[] = [];
  if (o.keycheck) for (const producer of PRODUCERS) {
    const d = join(o.keycheck, producer); if (!existsSync(d)) continue;
    for (const file of readdirSync(d).sort()) {
      if (file.endsWith(".log")) continue;
      const m = file.match(/^(.+)\.(\d+)\.txt$/); if (!m) { checkFailures.push({ producer, file, error: "file name not <case id>.<kk>.txt" }); continue; }
      const p = readObject(readFileSync(join(d, file), "utf8"));
      if (!p.ok) { checkFailures.push({ producer, file, error: p.error }); continue; }
      if (p.value.case !== undefined && String(p.value.case) !== m[1]) checkFailures.push({ producer, file, error: "case field " + p.value.case + " differs from the file name; the file name is used" });
      if (!checks.has(m[1])) checks.set(m[1], []); checks.get(m[1])!.push({ producer, file, value: p.value });
    }
  }

  const keyFiles = readdirSync(o.key).filter((f) => /^K.*\.json$/.test(f)).sort();
  const results: any[] = []; const notBuilt: string[] = []; const fams: Record<string, any[]> = {};
  for (const kf of keyFiles) {
    const k = JSON.parse(readFileSync(join(o.key, kf), "utf8")) as { family: string; cases: KeyCase[] };
    for (const c of k.cases) {
      const views = info.filter((i) => i.case === c.id);
      if (!views.length) { notBuilt.push(c.id); continue; }
      const ids = new Set(views.map((v) => v.id));
      const chosen = replies.filter((r) => ids.has(r.id) && r.run === run && ((r.kind === "scan" && r.layout === layout && r.variant === variant) || r.kind === "linked" || r.kind === "source"));
      const packetsAsked: Record<Producer, string[]> = { opus: [], codex: [] };
      const asked: Record<Producer, Set<string>> = { opus: new Set(), codex: new Set() };
      const parseFailures: any[] = [], unknownHandles: any[] = [], uncovered: any[] = [], own: any[] = []; const nm: Naming[] = [];
      for (const r of chosen) {
        const x = readOf(r);
        if (!x.ok) { parseFailures.push({ producer: r.producer, packet: r.packet, file: r.file, error: x.error }); continue; }
        packetsAsked[r.producer].push(r.packet);
        for (const h of Object.values<any>(unitHandles(o.maps, r)!)) asked[r.producer].add(h.key);
        nm.push(...x.namings);
        for (const h of x.unknown) unknownHandles.push({ producer: r.producer, packet: r.packet, handle: h });
        for (const t of x.uncovered) uncovered.push({ producer: r.producer, packet: r.packet, text: t });
        for (const e of x.own) own.push({ producer: r.producer, packet: r.packet, entry: e });
      }
      const verdicts = (what: "claims" | "decoys", n: string) => (checks.get(c.id) ?? []).flatMap((ch) => arr(ch.value[what]).filter((e) => String(e?.n) === n).map((e) => ({ producer: ch.producer, file: ch.file, verdict: str(e?.verdict) })));
      const claimParts = new Set((c.claims ?? []).map((x) => x.part));
      const decoys = (c.decoys ?? []).map((d, i) => ({ ...d, n: String(d.n ?? i + 1) }));
      const decoyParts = new Set(decoys.map((d) => d.part));
      const claims = (c.claims ?? []).map((cl) => {
        const n = String(cl.n); const check = verdicts("claims", n);
        const scored = !check.some((v) => v.verdict === "reject" || v.verdict === "unsure");
        const named: any = {}; const ask: any = {};
        for (const p of PRODUCERS) {
          const mine = nm.filter((x) => x.producer === p && x.key === cl.part);
          ask[p] = asked[p].has(cl.part);
          named[p] = { S: mine.some((x) => x.how === "report" || x.how === "candidate"), L: mine.some((x) => x.how === "linked"), weakL: mine.some((x) => x.how === "weak") };
        }
        const o2 = named.opus.S || named.opus.L, c2 = named.codex.S || named.codex.L;
        return { n: cl.n, part: cl.part, scored, check, asked: ask, named, by: o2 && c2 ? "both" : o2 ? "opus" : c2 ? "codex" : "none" };
      });
      const premise = (key: string) => (c.claims ?? []).filter((x) => (x.with ?? []).includes(key)).map((x) => x.n);
      const strong = nm.filter((x) => x.how !== "weak");
      const decoysNamed = strong.filter((x) => decoyParts.has(x.key)).map((x) => ({ part: x.key, producer: x.producer, packet: x.packet, how: x.how }));
      const decoysWeak = nm.filter((x) => x.how === "weak" && decoyParts.has(x.key)).map((x) => ({ part: x.key, producer: x.producer, packet: x.packet }));
      const outside = (x: Naming) => !claimParts.has(x.key) && !decoyParts.has(x.key);
      const outOfKey = strong.filter(outside).map((x) => ({ part: x.key, title: x.title, producer: x.producer, packet: x.packet, how: x.how, relation: x.relation, why: x.why, ...(premise(x.key).length ? { premiseOf: premise(x.key) } : {}) }));
      const outOfKeyWeak = nm.filter((x) => x.how === "weak" && outside(x)).map((x) => ({ part: x.key, title: x.title, producer: x.producer, packet: x.packet, why: x.why }));
      const decoyChecks = decoys.map((d) => ({ n: d.n, part: d.part, check: verdicts("decoys", d.n) })).filter((d) => d.check.length);
      const kindChecks = (checks.get(c.id) ?? []).filter((ch) => ch.value.kind !== undefined).map((ch) => ({ producer: ch.producer, file: ch.file, kind: ch.value.kind }));
      const v0 = views[0];
      const res = { case: c.id, family: k.family, kind: c.kind ?? v0.kind, class: c.class ?? v0.class, builds: views.map((v) => ({ id: v.id, view: v.view })), packetsAsked, parseFailures, unknownHandles, claims, decoysNamed, decoysWeak, outOfKey, outOfKeyWeak, uncovered, own, decoyChecks, kindChecks };
      results.push(res); (fams[k.family] ??= []).push(res);
    }
  }

  const summarise = (rs: any[]) => {
    const all = rs.flatMap((r) => r.claims.map((cl: any) => ({ case: r.case, ...cl })));
    const scored = all.filter((x) => x.scored);
    const per: any = {};
    for (const p of PRODUCERS) {
      const a = scored.filter((x) => x.asked[p]);
      per[p] = { asked: a.length, named: a.filter((x) => x.named[p].S || x.named[p].L).length, S: a.filter((x) => x.named[p].S).length, L: a.filter((x) => x.named[p].L).length, weakOnly: a.filter((x) => !x.named[p].S && !x.named[p].L && x.named[p].weakL).length };
    }
    const both = scored.filter((x) => x.asked.opus && x.asked.codex);
    const askedAny = scored.filter((x) => x.asked.opus || x.asked.codex);
    const brief = (x: any) => ({ case: x.case, n: x.n, part: x.part, asked: x.asked, weak: PRODUCERS.filter((p) => x.named[p].weakL) });
    const oo: any = {};
    for (const r of rs) for (const p of PRODUCERS) { const ps = new Set(r.outOfKey.filter((x: any) => x.producer === p).map((x: any) => x.part)); if (ps.size) ((oo[r.case] ??= {})[p] = ps.size); }
    const dn = new Set(rs.flatMap((r) => r.decoysNamed.map((d: any) => r.case + " " + d.part)));
    return {
      claims: all.length, scored: scored.length, disputed: all.filter((x) => !x.scored).map((x) => ({ case: x.case, n: x.n, part: x.part, check: x.check })),
      askedOfBoth: both.length,
      askedOfBothNamed: { opus: both.filter((x) => x.by === "both" || x.by === "opus").length, codex: both.filter((x) => x.by === "both" || x.by === "codex").length, either: both.filter((x) => x.by !== "none").length, both: both.filter((x) => x.by === "both").length, neither: both.filter((x) => x.by === "none").length },
      opus: per.opus, codex: per.codex,
      either: { asked: askedAny.length, named: askedAny.filter((x) => x.by !== "none").length },
      neither: askedAny.filter((x) => x.by === "none").map(brief),
      notAsked: scored.filter((x) => !x.asked.opus && !x.asked.codex).map((x) => ({ case: x.case, n: x.n, part: x.part })),
      outOfKey: oo,
      decoysNamed: { parts: dn.size, opus: new Set(rs.flatMap((r) => r.decoysNamed.filter((d: any) => d.producer === "opus").map((d: any) => r.case + " " + d.part))).size, codex: new Set(rs.flatMap((r) => r.decoysNamed.filter((d: any) => d.producer === "codex").map((d: any) => r.case + " " + d.part))).size },
      parseFailures: rs.reduce((a, r) => a + r.parseFailures.length, 0),
    };
  };
  const summary = { families: Object.fromEntries(Object.entries(fams).map(([f, rs]) => [f, summarise(rs)])), overall: summarise(results) };
  const noReplies = results.flatMap((r) => r.parseFailures.map((f: any) => ({ case: r.case, ...f })));
  const out = { params: { out: o.out, maps: o.maps, key: o.key, caseinfo: o.caseinfo, keycheck: o.keycheck ?? null, layout, variant, run }, notBuilt, unknownReplyFiles: unknownFiles, skippedReplyFiles: skippedFiles.length, noReplies, keycheckFailures: checkFailures, cases: results, summary };
  mkdirSync(dirname(o.to), { recursive: true });
  writeFileSync(o.to, JSON.stringify(out, null, 1) + "\n");
  const s = summary.overall;
  console.log(JSON.stringify({ cases: results.length, notBuilt, claims: s.claims, scored: s.scored, disputed: s.disputed.length, askedOfBoth: s.askedOfBoth, askedOfBothNamed: s.askedOfBothNamed, neither: s.neither.length, parseFailures: s.parseFailures }));
}

if (import.meta.main) main();
