const KIT = /\/dist\/src\/(?:resonators\/[^/]+\/|weapons\/|echoes\/)[^/]+\.js$|\/dist\/src\/resonators\/status\.js$/;
// one copy for all clones: the solver reads builds back out of the stat tables' registries, and
// the pages test `instanceof Echo`
const SHARED = /\/echoes\/(?:mainstats|substats|echoes)\.js$/;

export const clones = (url) => KIT.test(url) && !SHARED.test(url);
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
