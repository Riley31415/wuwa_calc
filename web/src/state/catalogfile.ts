// Its `stamp` is the hash of the WASM it was asked of.
export async function readCatalogFile<T>(): Promise<T & { stamp: string }> {
  const file = await fetch(new URL("../wasm/catalog.json", import.meta.url), { cache: "no-cache" });
  if (!file.ok) throw new Error(`catalog.json: ${file.status}`);
  return file.json() as Promise<T & { stamp: string }>;
}
