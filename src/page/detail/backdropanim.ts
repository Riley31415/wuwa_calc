// The subset of spine-webgl 4.1 (vendor/spine-webgl.min.js, loaded on first use as `window.spine`) played here
interface SpineContext { gl: WebGLRenderingContext; removeRestorable(r: unknown): void }
interface SkeletonData { animations: { name: string }[] }
/** A mesh attachment: its triangles, page-normalised UVs, and world vertices as its slot places them. */
interface Mesh {
  triangles: ArrayLike<number>;
  uvs: ArrayLike<number>;
  worldVerticesLength: number;
  region: { page: { width: number; height: number } } | null;
  computeWorldVertices(slot: unknown, start: number, count: number, out: Float32Array, offset: number,
    stride: number): void;
}
interface Skeleton {
  data: SkeletonData;
  slots: { getAttachment(): object | null }[];
  setToSetupPose(): void;
  updateWorldTransform(): void;
  getBounds(offset: { x: number; y: number }, size: { x: number; y: number }, temp: number[]): void;
}
interface Atlas {
  pages: { name: string; width: number; height: number; setTexture(t: unknown): void }[];
  dispose(): void;
}
interface Camera { position: { x: number; y: number }; setViewport(w: number, h: number): void }
interface Spine {
  ManagedWebGLRenderingContext: new (gl: WebGLRenderingContext) => SpineContext;
  TextureAtlas: new (text: string) => Atlas;
  AtlasAttachmentLoader: new (atlas: Atlas) => unknown;
  SkeletonBinary: new (loader: unknown) => { readSkeletonData(bytes: Uint8Array): SkeletonData };
  Skeleton: new (data: SkeletonData) => Skeleton;
  AnimationStateData: new (data: SkeletonData) => unknown;
  AnimationState: new (data: unknown) => {
    setAnimation(track: number, name: string, loop: boolean): unknown;
    update(dt: number): void;
    apply(skeleton: Skeleton): boolean;
  };
  Vector2: new () => { x: number; y: number };
  GLTexture: new (ctx: SpineContext, image: ImageBitmap) => { _image: unknown; texture: WebGLTexture };
  SceneRenderer: new (canvas: HTMLCanvasElement, ctx: SpineContext) => {
    camera: Camera;
    begin(): void;
    drawSkeleton(skeleton: Skeleton, premultipliedAlpha: boolean): void;
    end(): void;
    dispose(): void;
  };
}
declare global { interface Window { spine?: Spine } }

let runtime: Promise<Spine> | null = null;
function loadRuntime(): Promise<Spine> {
  return runtime ??= new Promise((resolve, reject) => {
    const script = document.head.appendChild(document.createElement("script"));
    script.src = "./vendor/spine-webgl.min.js";
    script.onload = () => (window.spine ? resolve(window.spine) : reject(new Error("no spine runtime")));
    script.onerror = () => {
      runtime = null;
      reject(new Error("spine runtime failed to load"));
    };
  });
}

/** What a set is drawn on, in linear light as the game adds its light to what is behind: the backdrop's art where its
 *  stage lies on it (`at` as ANIMATED_ART has it), a flat `#rrggbb` off its edges or with none (black unless given:
 *  only animtest.html gives one). */
export interface Under { art: string | null; at: readonly number[]; ground?: string }

/** What plays in the backdrop now: its set's folder, what it is on, and how to stop it. */
let playing: { el: HTMLElement; key: string; stop(): void } | null = null;

/** Play the animated set in `dir` (res/animated/<id>/) in `el`, its stage on the backdrop, drawn on `under`. Its
 *  firstframe.webp stays up until the first frame, for good where WebGL2 or the load fails; null stops it. */
export function animateBackdrop(el: HTMLElement | null, dir: string | null, under: Under | null = null): void {
  const key = `${dir} ${JSON.stringify(under)}`;
  if (playing && playing.el === el && playing.key === key) return;
  playing?.stop();
  playing = null;
  if (!el || !dir || !under || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  // 4 GB or less (Chromium's rounded figure; others leave it unset): an 8192-wide page's decode can cost the tab
  if (((navigator as { deviceMemory?: number }).deviceMemory ?? Infinity) <= 4) return;
  const canvas = el.appendChild(document.createElement("canvas"));
  let stopped = false, dispose = (): void => {};
  const stop = (): void => {
    if (playing?.stop === stop) playing = null;
    stopped = true;
    dispose();
    canvas.remove();
    el.classList.remove("animated");
  };
  playing = { el, key, stop };
  play(canvas, dir, under, () => stopped, stop).then((d) => {
    dispose = d;
    if (stopped) d();
  }).catch((e: unknown) => {
    console.warn("animated backdrop:", e);
    stop();
  });
}

/** Load and start the set in `dir` on `canvas`, its stage: a square around its setup pose, as firstframe.webp is.
 *  Drawn as a game engine draws it, blended in linear light (`linearTarget`), over `under`. */
async function play(canvas: HTMLCanvasElement, dir: string, under: Under, stopped: () => boolean,
    lost: () => void): Promise<() => void> {
  const spine = await loadRuntime();
  const fetchOk = async (file: string, from = dir): Promise<Response> => {
    const res = await fetch(from + file);
    if (!res.ok) throw new Error(`${from}${file}: ${res.status}`);
    return res;
  };
  const [skel, atlasText] = await Promise.all([
    fetchOk("skel.skel").then((r) => r.arrayBuffer()), fetchOk("atlas.atlas").then((r) => r.text())]);
  // blurred and dimmed under the page: half the window's longer side, at most 640, looks the same as full size
  const side = Math.min(640, Math.ceil(Math.max(innerWidth, innerHeight) / 2));
  canvas.width = canvas.height = side;
  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false });
  if (!gl) throw new Error("no WebGL2");
  // an additive layer (dst ONE) leaves the alpha under it: light on what the set is on, not cover over it
  const blend = gl.blendFuncSeparate.bind(gl);
  gl.blendFuncSeparate = (sc, dc, sa, da) => blend(sc, dc, dc === gl.ONE ? gl.ZERO : sa, da);
  const ctx = new spine.ManagedWebGLRenderingContext(gl);
  const atlas = new spine.TextureAtlas(atlasText);
  // meshes take their UVs off the page's size as they load: a stand-in until the real texture is up
  for (const page of atlas.pages) page.setTexture({ getImage: () => page, setFilters() {}, setWraps() {} });
  const skeleton = new spine.Skeleton(new spine.SkeletonBinary(new spine.AtlasAttachmentLoader(atlas))
    .readSkeletonData(new Uint8Array(skel)));
  skeleton.setToSetupPose();
  skeleton.updateWorldTransform();
  const at = new spine.Vector2(), size = new spine.Vector2();
  skeleton.getBounds(at, size, []);
  const view = Math.max(size.x, size.y);
  // pages shrunk to what the canvas shows and the GPU holds: by the texels per unit the meshes draw at, the atlas's
  // `scale:` only where there are none (it is wrong on some sets: Hsin's says 1, her meshes draw 0.3)
  const density = texelsPerUnit(skeleton) ?? Number(/^scale:\s*([\d.]+)/m.exec(atlasText)?.[1] ?? 1);
  const maxTex = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
  const target = linearTarget(gl, side);
  const [x, y, w, aspect] = under.at as [number, number, number, number];
  // the art at the canvas's own scale, so it matches the stage's texels
  const bitmap = under.art === null ? null : await createImageBitmap(await (await fetchOk(under.art, "")).blob(), {
    premultiplyAlpha: "none", colorSpaceConversion: "none", resizeQuality: "high",
    resizeWidth: Math.round(side / w), resizeHeight: Math.round(side / w / aspect) });
  target.under(under.ground ?? "#000000", bitmap, bitmap ? [x, y, w, w * aspect] : [-2, -2, 0, 0]);
  bitmap?.close();
  for (const page of atlas.pages) {
    const blob = await (await fetchOk(page.name)).blob();
    const k = Math.min(1, side / view / density, maxTex / page.width, maxTex / page.height);
    // straight alpha, premultiplied below in linear light
    const bitmap = await createImageBitmap(blob, {
      premultiplyAlpha: "none", colorSpaceConversion: "none", resizeQuality: "high",
      resizeWidth: Math.max(1, Math.round(page.width * k)), resizeHeight: Math.max(1, Math.round(page.height * k)),
    });
    const texture = new spine.GLTexture(ctx, bitmap);
    texture.texture = target.premultiply(bitmap, texture.texture);
    // a lost context drops the whole player rather than re-uploading from a closed bitmap
    ctx.removeRestorable(texture);
    bitmap.close();
    // a sequence's region swaps redo those UVs off the image's size: the page's, not the shrunk one
    texture._image = page;
    page.setTexture(texture);
  }
  const renderer = new spine.SceneRenderer(canvas, ctx);
  renderer.camera.position.x = at.x + size.x / 2;
  renderer.camera.position.y = at.y + size.y / 2;
  renderer.camera.setViewport(view, view);
  const state = new spine.AnimationState(new spine.AnimationStateData(skeleton.data));
  const anims = skeleton.data.animations;
  const idle = anims.find((a) => a.name.toLowerCase().includes("idle")) ?? anims[0];
  if (idle) state.setAnimation(0, idle.name, true);

  let frame = 0, last = performance.now(), first = true;
  const tick = (now: number): void => {
    frame = requestAnimationFrame(tick);
    // 30 a second: the blur over it is redrawn with every frame
    if (now - last < 1000 / 30 || stopped() || document.body.classList.contains("nobanners")) return;
    // the first drawn frame is the idle's own first, the one firstframe.webp was captured at, so the swap holds still
    state.update(first ? 0 : Math.min((now - last) / 1000, 0.1));
    last = now;
    state.apply(skeleton);
    skeleton.updateWorldTransform();
    gl.bindFramebuffer(gl.FRAMEBUFFER, target.fbo);
    gl.viewport(0, 0, side, side);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    renderer.begin();
    renderer.drawSkeleton(skeleton, true);
    renderer.end();
    target.present();
    if (first) {
      first = false;
      canvas.parentElement?.classList.add("animated");
    }
  };
  const dispose = (): void => {
    cancelAnimationFrame(frame);
    target.dispose();
    renderer.dispose();
    atlas.dispose();
    gl.getExtension("WEBGL_lose_context")?.loseContext();
  };
  canvas.addEventListener("webglcontextlost", () => {
    if (!stopped()) lost();
  });
  frame = requestAnimationFrame(tick);
  return dispose;
}

/** The texels per skeleton unit the set's meshes draw at in its setup pose: the lower quartile over their triangles, so
 *  its sparser parts keep their texels too (Changli's banners blur at the median). Undefined with no meshes. */
function texelsPerUnit(skeleton: Skeleton): number | undefined {
  const found: number[] = [];
  for (const slot of skeleton.slots) {
    const a = slot.getAttachment();
    if (!a || !("triangles" in a)) continue;
    const mesh = a as Mesh, page = mesh.region?.page;
    if (!page) continue;
    const v = new Float32Array(mesh.worldVerticesLength);
    mesh.computeWorldVertices(slot, 0, mesh.worldVerticesLength, v, 0, 2);
    const t = mesh.triangles, uv = mesh.uvs;
    for (let i = 0; i + 2 < t.length; i += 3) {
      const [p, q, r] = [t[i]! * 2, t[i + 1]! * 2, t[i + 2]! * 2];
      const world = Math.abs((v[q]! - v[p]!) * (v[r + 1]! - v[p + 1]!) - (v[r]! - v[p]!) * (v[q + 1]! - v[p + 1]!));
      const texels = page.width * page.height
        * Math.abs((uv[q]! - uv[p]!) * (uv[r + 1]! - uv[p + 1]!) - (uv[r]! - uv[p]!) * (uv[q + 1]! - uv[p + 1]!));
      // slivers and near-empty triangles say nothing about the scale
      if (world > 200 && texels > 8) found.push(Math.sqrt(texels / world));
    }
  }
  found.sort((x, y) => x - y);
  return found[found.length >> 2];
}

/** An sRGB framebuffer for the set to blend into in linear light, the pass that puts it on the canvas (decoded as it
 *  is read, laid over what it is on, encoded back by the shader), and the one that premultiplies a page in linear light
 *  for every blend mode. */
function linearTarget(gl: WebGL2RenderingContext, side: number): { fbo: WebGLFramebuffer; present(): void;
    premultiply(image: ImageBitmap, old: WebGLTexture): WebGLTexture; dispose(): void;
    under(ground: string, art: ImageBitmap | null, at: readonly number[]): void; } {
  const srgbTexture = (w: number, h: number, filter: number): WebGLTexture => {
    const tex = gl.createTexture()!;
    gl.bindTexture(gl.TEXTURE_2D, tex);
    gl.texStorage2D(gl.TEXTURE_2D, 1, gl.SRGB8_ALPHA8, w, h);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    return tex;
  };
  const tex = srgbTexture(side, side, gl.NEAREST);
  const fbo = gl.createFramebuffer()!;
  gl.bindFramebuffer(gl.FRAMEBUFFER, fbo);
  gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex, 0);
  gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  const compile = (type: number, text: string): WebGLShader => {
    const shader = gl.createShader(type)!;
    gl.shaderSource(shader, `#version 300 es
      precision highp float;
      ${text}`);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(shader) ?? "shader");
    return shader;
  };
  const vertex = compile(gl.VERTEX_SHADER, `in vec2 p; out vec2 uv;
    void main() { uv = p * 0.5 + 0.5; gl_Position = vec4(p, 0.0, 1.0); }`);
  const encode = (v: string): string => `mix(${v} * 12.92, 1.055 * pow(${v}, vec3(1.0 / 2.4)) - 0.055, `
    + `step(0.0031308, ${v}))`;
  const program = (body: string): WebGLProgram => {
    const prog = gl.createProgram()!;
    gl.attachShader(prog, vertex);
    gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, `uniform sampler2D t, b; uniform vec3 g; uniform vec4 m;
      in vec2 uv; out vec4 o;
      void main() { vec4 c = texture(t, uv); ${body} }`));
    gl.bindAttribLocation(prog, 0, "p");
    gl.linkProgram(prog);
    return prog;
  };
  // premultiplied linear in, laid over what it is on in linear light, encoded by hand (the canvas is no sRGB
  // buffer): the art at `m` (the stage's left, top, width and height on it), the ground `g` off its edges
  const over = program(`vec2 a = m.xy + vec2(uv.x, 1.0 - uv.y) * m.zw;
    vec3 l = (a == clamp(a, 0.0, 1.0) ? texture(b, a).rgb : g) * (1.0 - c.a) + c.rgb;
    l = min(l, vec3(1.0)); o = vec4(${encode("l")}, 1.0);`);
  let art: WebGLTexture | null = null;
  // read decoded, written to an sRGB texture: premultiplied in linear light, encoded on the way out
  const premul = program("o = vec4(c.rgb * c.a, c.a);");
  // its own vertex array, so the runtime's attribute state is never touched
  const vao = gl.createVertexArray(), buf = gl.createBuffer();
  gl.bindVertexArray(vao);
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
  gl.enableVertexAttribArray(0);
  gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
  gl.bindVertexArray(null);
  const draw = (prog: WebGLProgram, from: WebGLTexture, into: WebGLFramebuffer | null, w: number, h: number): void => {
    gl.bindFramebuffer(gl.FRAMEBUFFER, into);
    gl.viewport(0, 0, w, h);
    gl.disable(gl.BLEND);
    gl.useProgram(prog);
    if (prog === over && art) {
      gl.activeTexture(gl.TEXTURE1);
      gl.bindTexture(gl.TEXTURE_2D, art);
    }
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, from);
    gl.uniform1i(gl.getUniformLocation(prog, "t"), 0);
    gl.bindVertexArray(vao);
    gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    gl.bindVertexArray(null);
    gl.enable(gl.BLEND);
  };
  return {
    fbo,
    present: () => draw(over, tex, null, side, side),
    under(ground, image, at) {
      gl.useProgram(over);
      const hex = (i: number): number => ((v) => v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)(
        parseInt(ground.slice(i, i + 2), 16) / 255);
      gl.uniform3f(gl.getUniformLocation(over, "g"), hex(1), hex(3), hex(5));
      gl.uniform4f(gl.getUniformLocation(over, "m"), at[0]!, at[1]!, at[2]!, at[3]!);
      if (!image) return;
      // decoded as it is read, its rows top first as the art's fractions run
      art = srgbTexture(image.width, image.height, gl.LINEAR);
      gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, image);
      gl.uniform1i(gl.getUniformLocation(over, "b"), 1);
    },
    premultiply(image, old) {
      // the page as sRGB, so the read decodes it; then its premultiplied copy takes the runtime texture's place
      const straight = srgbTexture(image.width, image.height, gl.NEAREST);
      gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false);
      gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, gl.RGBA, gl.UNSIGNED_BYTE, image);
      const out = srgbTexture(image.width, image.height, gl.LINEAR);
      const pass = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, pass);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, out, 0);
      draw(premul, straight, pass, image.width, image.height);
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.deleteFramebuffer(pass);
      gl.deleteTexture(straight);
      gl.deleteTexture(old);
      return out;
    },
    dispose() {
      gl.deleteFramebuffer(fbo);
      gl.deleteTexture(tex);
      gl.deleteProgram(over);
      gl.deleteProgram(premul);
      if (art) gl.deleteTexture(art);
      gl.deleteBuffer(buf);
      gl.deleteVertexArray(vao);
    },
  };
}
