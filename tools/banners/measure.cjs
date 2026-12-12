// Each animated set's setup pose, measured as the player measures it (backdropanim.ts `texelsPerUnit`), for setup.py:
// node tools/banners/measure.cjs [id ...] -> JSON { id: { view, pageW, q25, q90 } } on stdout
const fs = require("fs"), path = require("path"), vm = require("vm");

const root = path.join(__dirname, "..", "..");
const ctx = { console, Math, Float32Array, Uint8Array, Int32Array, Int16Array, Uint16Array, Array, Object, Map, Set,
  DataView, ArrayBuffer, TextDecoder, Error, Number, String, JSON, Symbol, Promise };
ctx.window = ctx;
ctx.self = ctx;
vm.createContext(ctx);
vm.runInContext(fs.readFileSync(path.join(root, "vendor/spine-webgl.min.js"), "utf8") + ";this.spine=spine;", ctx);
const spine = ctx.spine;

const ids = process.argv.slice(2);
const out = {};
for (const id of ids.length ? ids : fs.readdirSync(path.join(root, "res/animated"))) {
  const dir = path.join(root, "res/animated", id);
  const atlas = new spine.TextureAtlas(fs.readFileSync(path.join(dir, "atlas.atlas"), "utf8"));
  // UVs come off the page's size as the atlas states it: no image needed
  for (const p of atlas.pages) p.setTexture({ getImage: () => p, setFilters() {}, setWraps() {} });
  const data = new spine.SkeletonBinary(new spine.AtlasAttachmentLoader(atlas))
    .readSkeletonData(new Uint8Array(fs.readFileSync(path.join(dir, "skel.skel"))));
  const sk = new spine.Skeleton(data);
  sk.setToSetupPose();
  sk.updateWorldTransform();
  const at = new spine.Vector2(), size = new spine.Vector2();
  sk.getBounds(at, size, []);
  // texels per skeleton unit over every mesh triangle, slivers and near-empty ones left out
  const found = [];
  for (const slot of sk.slots) {
    const a = slot.getAttachment();
    const page = a && a.triangles && a.region && a.region.page;
    if (!page) continue;
    const v = new Float32Array(a.worldVerticesLength);
    a.computeWorldVertices(slot, 0, a.worldVerticesLength, v, 0, 2);
    const t = a.triangles, uv = a.uvs;
    for (let i = 0; i + 2 < t.length; i += 3) {
      const [p, q, r] = [t[i] * 2, t[i + 1] * 2, t[i + 2] * 2];
      const world = Math.abs((v[q] - v[p]) * (v[r + 1] - v[p + 1]) - (v[r] - v[p]) * (v[q + 1] - v[p + 1]));
      const texels = page.width * page.height
        * Math.abs((uv[q] - uv[p]) * (uv[r + 1] - uv[p + 1]) - (uv[r] - uv[p]) * (uv[q + 1] - uv[p + 1]));
      if (world > 200 && texels > 8) found.push(Math.sqrt(texels / world));
    }
  }
  found.sort((x, y) => x - y);
  out[id] = { view: Math.max(size.x, size.y), pageW: atlas.pages[0].width, pages: atlas.pages.length,
    q25: found[found.length >> 2], q90: found[Math.floor(found.length * 0.9)] };
}
process.stdout.write(JSON.stringify(out));
