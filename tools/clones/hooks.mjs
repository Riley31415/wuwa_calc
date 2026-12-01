// What a clone is, for Node (the module hooks node.mjs registers) and for the bundle (build.mjs): a module imported as
// `x.js?clone=N` is evaluated again, and so is every kit, weapon and echo module it imports, each Gear a new object.
// the Negative Statuses too (resonators/status.js): one of each per clone, as their own kit debuffs are
const KIT = /\/dist\/src\/(?:resonators\/[^/]+\/|weapons\/|echoes\/)[^/]+\.js$|\/dist\/src\/resonators\/status\.js$/;
// the stat tables hold the registries the solver reads builds back out of, and echoes.js the `Echo` class the pages
// tell an echo apart by (`instanceof`): one copy for everybody — its caches key on each clone's own builds anyway
const SHARED = /\/echoes\/(?:mainstats|substats|echoes)\.js$/;

/** Whether a clone takes its own copy of the module at `url`. */
export const clones = (url) => KIT.test(url) && !SHARED.test(url);
/** Clone N's copy of a module's source: a check on a resonator's name reads the name teams.ts gives that clone
 *  ("Lucy #2"), so a clone still passes its own kit's and its echoes' named-wearer checks. */
export const cloneSource = (text, n) =>
  text.replace(/(\bresonator\??\.name [!=]== "|\bwears\(")([^"]+)"/g, `$1$2 #${n}"`);

export async function resolve(specifier, context, nextResolve) {
  const found = await nextResolve(specifier, context);
  const tag = context.parentURL ? new URL(context.parentURL).searchParams.get("clone") : null;
  if (!tag || found.url.includes("?") || !clones(found.url)) return found;
  return { ...found, url: `${found.url}?clone=${tag}` };
}

export async function load(url, context, nextLoad) {
  const loaded = await nextLoad(url, context);
  const tag = url.startsWith("file:") ? new URL(url).searchParams.get("clone") : null;
  return tag && loaded.source ? { ...loaded, source: cloneSource(String(loaded.source), tag) } : loaded;
}
