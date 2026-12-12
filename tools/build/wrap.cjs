// node tools/build/wrap.cjs [--check] [files...] — break every .ts line over 120 columns at a legal point (default: all of
// src/ and tools/): after a comma or && / ||, before a ?: branch or a chained call, an unbraced if/for body onto its
// own
// line, a one-line braced block onto real lines, a long comment refilled. Nothing inside a template literal is touched.
// Only whitespace and comment layout change: each file's token stream is compared before it is written.
const ts = require("typescript");
const fs = require("fs");
const path = require("path");
const LIMIT = 120;
// an import or re-export stays on one line, however long
const IMPORT = /^(?:import|export)\b[^=(]*\bfrom\s+"[^"]+";?\s*$/;
const K = ts.SyntaxKind;
const BINARY = new Set([K.AmpersandAmpersandToken, K.BarBarToken, K.QuestionQuestionToken, K.BarToken,
  K.AmpersandToken]);
// comparisons and arithmetic: a break there reads badly, so only where nothing else fits
const WEAK = new Set([K.PlusToken, K.MinusToken, K.AsteriskToken, K.SlashToken, K.EqualsEqualsEqualsToken,
  K.ExclamationEqualsEqualsToken, K.EqualsEqualsToken, K.ExclamationEqualsToken, K.LessThanToken, K.GreaterThanToken,
  K.LessThanEqualsToken, K.GreaterThanEqualsToken]);
const isAssign = (k) => k >= K.FirstAssignment && k <= K.LastAssignment;

function analyse(text, file) {
  const sf = ts.createSourceFile(file, text, ts.ScriptTarget.ES2022, true);
  const tokens = [], cands = [], blocks = [], comments = [], templates = [];
  const seen = new Set();
  const note = (ranges) => {
    for (const r of ranges ?? []) if (!seen.has(r.pos)) { seen.add(r.pos); comments.push(r); }
  };
  const add = (at, cls, before) => cands.push({ at, cls, before: !!before });
  const walk = (n) => {
    if (n.kind >= K.FirstJSDocNode && n.kind <= K.LastJSDocNode) return;
    if (ts.isBinaryExpression(n)) {
      const op = n.operatorToken;
      if (BINARY.has(op.kind)) add(op.end, "op");
      else if (WEAK.has(op.kind)) add(op.end, "weak");
      else if (isAssign(op.kind)) add(op.end, "assign");
    } else if (ts.isConditionalExpression(n)) {
      add(n.questionToken.getStart(sf), "op", true);
      add(n.colonToken.getStart(sf), "op", true);
    } else if (ts.isArrowFunction(n) && !ts.isBlock(n.body)) add(n.equalsGreaterThanToken.end, "arrow");
    else if ((ts.isVariableDeclaration(n) || ts.isPropertyDeclaration(n) || ts.isTypeAliasDeclaration(n)) &&
        (n.initializer || n.type)) {
      const eq = n.getChildren(sf).find((c) => c.kind === K.EqualsToken);
      if (eq) add(eq.end, "assign");
    } else if ((ts.isCallExpression(n) || ts.isNewExpression(n)) && n.arguments?.length) {
      const open = n.getChildren(sf).find((c) => c.kind === K.OpenParenToken);
      if (open) add(open.end, "open");
    } else if (ts.isArrayLiteralExpression(n) && n.elements.length) add(n.getStart(sf) + 1, "open");
    else if (ts.isObjectLiteralExpression(n) && n.properties.length) add(n.getStart(sf) + 1, "open");
    else if (ts.isPropertyAccessExpression(n) && (ts.isCallExpression(n.expression) ||
        ts.isNonNullExpression(n.expression))) {
      const dot = n.questionDotToken ?? n.getChildren(sf).find((c) => c.kind === K.DotToken);
      if (dot) add(dot.getStart(sf), "chain", true);
    } else if (ts.isUnionTypeNode(n)) {
      for (const c of n.getChildren(sf))
        if (c.kind === K.SyntaxList)
        for (const b of c.getChildren(sf)) if (b.kind === K.BarToken) add(b.getStart(sf), "op", true);
    } else if (ts.isIfStatement(n) && !ts.isBlock(n.thenStatement)) add(n.thenStatement.getFullStart(), "body");
    else if ((ts.isForStatement(n) || ts.isForOfStatement(n) || ts.isForInStatement(n) || ts.isWhileStatement(n))
      && !ts.isBlock(n.statement)) add(n.statement.getFullStart(), "body");
    else if (ts.isBlock(n) || ts.isModuleBlock(n)) blocks.push(n);
    else if (ts.isTypeLiteralNode(n) || ts.isInterfaceDeclaration(n)) {
      for (const m of n.members) if (text[m.end - 1] === ";" || text[m.end - 1] === ",") add(m.end, "comma");
    } else if (ts.isTemplateExpression(n)) templates.push([n.getStart(sf), n.end]);
    const kids = n.getChildren(sf);
    if (!kids.length) {
      if (n.end > n.pos && n.kind !== K.EndOfFileToken) {
        tokens.push({ pos: n.getStart(sf), end: n.end, kind: n.kind });
        if (n.kind === K.CommaToken) add(n.end, "comma");
      }
      note(ts.getLeadingCommentRanges(text, n.pos));
      note(ts.getTrailingCommentRanges(text, n.end));
      return;
    }
    for (const k of kids) walk(k);
  };
  walk(sf);
  note(ts.getLeadingCommentRanges(text, sf.endOfFileToken.pos));
  tokens.sort((a, b) => a.pos - b.pos);
  // nothing breaks inside a template literal: a long one is split into two literals instead (splitstr.cjs)
  const kept = process.env.WRAP_TPL ? cands : cands.filter((c) => !templates.some(([a, b]) => c.at > a && c.at < b));
  return { sf, tokens, cands: kept, blocks, comments };
}
const tokenText = (text, file) => analyse(text, file).tokens.map((t) => text.slice(t.pos, t.end)).join("\u0001");

/** A comment line over the limit, refilled under the same prefix. */
function rewrapComment(line) {
  const m = /^(\s*)(\/\*\*?|\*|\/\/+)(\s*)(.*)$/.exec(line);
  if (!m) {
    // a bare line inside a block comment (commented-out code): refilled at its spaces, two deeper
    const pad = /^\s*/.exec(line)[0];
    const out = [];
    let cur = "";
    for (const w of line.trim().split(" ")) {
      const lead = out.length ? pad + "  " : pad;
      if (cur && (lead + cur + " " + w).length > LIMIT) { out.push(lead + cur); cur = w; }
      else cur = cur ? cur + " " + w : w;
    }
    out.push((out.length ? pad + "  " : pad) + cur);
    return out.every((l) => l.length <= LIMIT) && out.length > 1 ? out : null;
  }
  const [, indent, lead, gap, body] = m;
  const first = indent + lead + gap;
  const next = lead.startsWith("/*")
    ? `${indent} *${lead === "/**" ? " " : ""}${gap.length > 1 ? gap : " "}`.replace(/\s+$/, " ") + (gap.length > 1 ? ""
    : "") : first;
  const cont = lead.startsWith("/*") ? `${indent} *${gap.length ? gap + (lead === "/**" ? " " : "") : " "}` : first;
  void next;
  const words = body.split(" ");
  const out = [];
  let cur = first;
  let started = false;
  for (const w of words) {
    if (started && (cur + " " + w).length > LIMIT) { out.push(cur); cur = cont + w; }
    else { cur = started ? cur + " " + w : cur + w; started = true; }
  }
  out.push(cur);
  return out.every((l) => l.length <= LIMIT) && out.length > 1 ? out : null;
}

function fixOnce(text, file, unfixable) {
  const lines = text.split("\n");
  let off = 0;
  const starts = lines.map((l) => { const s = off; off += l.length + 1; return s; });
  let a = null;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.length <= LIMIT || unfixable.has(line)) continue;
    if (IMPORT.test(line)) continue;
    a ??= analyse(text, file);
    const ls = starts[i], le = ls + line.length;
    const indent = /^\s*/.exec(line)[0].length;
    const inComment = a.comments.find((c) => c.pos <= ls + indent && c.end >= le);
    if (inComment) {
      const re = rewrapComment(line);
      if (re) { lines.splice(i, 1, ...re); return lines.join("\n"); }
      unfixable.add(line);
      continue;
    }
    // a trailing comment goes on its own line above
    const trailing = a.comments.find((c) => c.pos > ls + indent && c.pos < le && c.end >= le &&
      text.slice(c.pos, c.pos + 2) === "//"
      && a.tokens.some((t) => t.pos >= ls && t.end <= c.pos));
    if (trailing) {
      const code = text.slice(ls, trailing.pos).replace(/\s+$/, "");
      lines.splice(i, 1, " ".repeat(indent) + text.slice(trailing.pos, le), code);
      return lines.join("\n");
    }
    // a braced block opened and closed on this line gets real lines
    const block = a.blocks.filter((b) => b.getStart(a.sf) >= ls && b.end <= le && b.statements.length)
      .sort((x, y) => (y.end - y.getStart(a.sf)) - (x.end - x.getStart(a.sf)))[0];
    if (block) {
      const open = block.getStart(a.sf), close = block.end - 1;
      const pad = " ".repeat(indent + 2);
      const body = block.statements.map((s) => pad + text.slice(s.getStart(a.sf), s.end).trim());
      // a comment before the closing brace stays inside
      const tail = text.slice(block.statements[block.statements.length - 1].end, close).trim();
      if (tail) body.push(pad + tail);
      const head = text.slice(ls, open + 1).replace(/\s+$/, "");
      const lead = text.slice(open + 1, block.statements[0].getStart(a.sf)).trim();
      if (lead) body.unshift(pad + lead);
      lines.splice(i, 1, head, ...body, " ".repeat(indent) + text.slice(close, le).trim());
      return lines.join("\n");
    }
    // greedy fill over the legal break points
    const depthAt = (at) => {
      let d = 0;
      for (const t of a.tokens) {
        if (t.pos < ls) continue;
        if (t.pos >= at) break;
        if (t.kind === K.OpenParenToken || t.kind === K.OpenBracketToken || t.kind === K.OpenBraceToken ||
          t.kind === K.TemplateHead) d++;
        else if (t.kind === K.CloseParenToken || t.kind === K.CloseBracketToken || t.kind === K.CloseBraceToken ||
          t.kind === K.TemplateTail) d--;
      }
      return d;
    };
    const opensBlock = /\{\s*$/.test(line);
    const cont = indent + (opensBlock ? 4 : 2);
    const mine = a.cands.filter((c) => c.at > ls + indent && c.at < le && text.slice(c.at, le).trim().length > 0
      && text.slice(ls, c.at).trim().length > 3);
    const pieces = [];
    let from = ls, width = 0, failed = false;
    for (;;) {
      const rest = text.slice(from, le).trim();
      const pad = pieces.length ? cont : indent;
      if (pad + rest.length <= LIMIT) { pieces.push(" ".repeat(pad) + rest); break; }
      const col = (c) => pad + text.slice(from, c.at).trim().length;
      const fits = mine.filter((c) => c.at > from && col(c) <= LIMIT && text.slice(from, c.at).trim().length > 3);
      const restFits = (c) => cont + text.slice(c.at, le).trim().length <= LIMIT;
      // a statement's unbraced body goes on its own line first: the outermost one on the line
      let pool = fits.filter((c) => c.cls === "body").slice(0, 1);
      if (!pool.length) pool = fits.filter((c) => c.cls === "comma" || c.cls === "op" || c.cls === "chain");
      if (!pool.length) pool = fits.filter((c) => (c.cls === "assign" || c.cls === "arrow") && restFits(c));
      if (!pool.length)
        pool = fits.filter((c) => c.cls === "open" || c.cls === "assign" || c.cls === "arrow" || c.cls === "weak");
      if (!pool.length) { failed = true; break; }
      let best = null, bestScore = -Infinity;
      for (const c of pool) {
        const score = col(c) - 20 * depthAt(c.at);
        if (score > bestScore) { bestScore = score; best = c; }
      }
      pieces.push(" ".repeat(pad) + text.slice(from, best.at).trim());
      from = best.at;
      if (++width > 40) { failed = true; break; }
    }
    if (failed) { unfixable.add(line); continue; }
    lines.splice(i, 1, ...pieces);
    return lines.join("\n");
  }
  return null;
}

const args = process.argv.slice(2);
const check = args[0] === "--check";
if (args.length === (check ? 1 : 0)) {
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) {
        if (e.name !== "out" && e.name !== "build") walk(p);
      } else if (e.name.endsWith(".ts")) args.push(p);
    }
  };
  walk(path.join(__dirname, "..", "..", "src"));
  walk(path.join(__dirname, ".."));
}
let long = 0, bad = 0, touched = 0;
for (const file of check ? args.slice(1) : args) {
  const orig = fs.readFileSync(file, "utf8");
  if (check) {
    orig.split("\n").forEach((l, i) => {
      if (l.length > LIMIT && !IMPORT.test(l)) { long++; console.log(`${file}:${i + 1}: ${l.length}`); }
    });
    continue;
  }
  let text = orig;
  const unfixable = new Set();
  for (let n = 0; n < 20000; n++) {
    const next = fixOnce(text, file, unfixable);
    if (next === null) break;
    text = next;
  }
  if (text !== orig) {
    if (tokenText(orig, file) !== tokenText(text, file)) {
      console.log(`TOKENS CHANGED, not written: ${file}`);
      bad++;
      continue;
    }
    fs.writeFileSync(file, text);
    touched++;
  }
  const left = text.split("\n").filter((l) => l.length > LIMIT && !IMPORT.test(l)).length;
  if (left) { long += left; console.log(`${file}: ${left} lines still over ${LIMIT}`); }
}
console.log(check ? `${long} long lines` : `wrapped ${touched} files, ${long} lines left, ${bad} refused`);
