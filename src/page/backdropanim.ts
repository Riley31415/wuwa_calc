// The subset of spine-webgl 4.1 (vendor/spine-webgl.min.js, loaded on first use as `window.spine`) played here
interface SpineContext { gl: WebGLRenderingContext; removeRestorable(r: unknown): void }
interface SkeletonData { animations: { name: string }[] }
interface Skeleton {
  data: SkeletonData;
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
  GLTexture: new (ctx: SpineContext, image: ImageBitmap) => { _image: unknown };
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

/** What plays in the backdrop now: its set's folder and how to stop it. */
let playing: { el: HTMLElement; dir: string; stop(): void } | null = null;

/** Play the animated set in `dir` (images/animated/<id>/) over the backdrop `el`, whose firstframe.webp stays up until
 *  the first frame and for good where WebGL or the load fails; null stops whatever plays. */
export function animateBackdrop(el: HTMLElement | null, dir: string | null): void {
  if (playing && playing.el === el && playing.dir === dir) return;
  playing?.stop();
  playing = null;
  if (!el || !dir || matchMedia("(prefers-reduced-motion: reduce)").matches) return;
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
  playing = { el, dir, stop };
  play(canvas, dir, () => stopped, stop).then((d) => {
    dispose = d;
    if (stopped) d();
  }).catch((e: unknown) => {
    console.warn("animated backdrop:", e);
    stop();
  });
}

/** Load and start the set in `dir` on `canvas`: a square around its setup pose, as its firstframe.webp is framed. */
async function play(canvas: HTMLCanvasElement, dir: string, stopped: () => boolean,
    lost: () => void): Promise<() => void> {
  const spine = await loadRuntime();
  const fetchOk = async (file: string): Promise<Response> => {
    const res = await fetch(dir + file);
    if (!res.ok) throw new Error(`${dir}${file}: ${res.status}`);
    return res;
  };
  const [skel, atlasText] = await Promise.all([
    fetchOk("skel.skel").then((r) => r.arrayBuffer()), fetchOk("atlas.atlas").then((r) => r.text())]);
  // blurred under the page, so CSS pixels are fine enough: no finer than the window's longer side
  const side = Math.min(1280, Math.max(innerWidth, innerHeight));
  canvas.width = canvas.height = side;
  const config = { alpha: true, premultipliedAlpha: true, antialias: false };
  const gl = (canvas.getContext("webgl2", config) ?? canvas.getContext("webgl", config)) as
    WebGLRenderingContext | null;
  if (!gl) throw new Error("no WebGL");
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
  // pages packed at `scale:` texels per skeleton unit, shrunk to what the canvas shows and the GPU holds
  const packed = Number(/^scale:\s*([\d.]+)/m.exec(atlasText)?.[1] ?? 1);
  const maxTex = gl.getParameter(gl.MAX_TEXTURE_SIZE) as number;
  for (const page of atlas.pages) {
    const blob = await (await fetchOk(page.name)).blob();
    const k = Math.min(1, side / view / packed, maxTex / page.width, maxTex / page.height);
    const bitmap = await createImageBitmap(blob, {
      premultiplyAlpha: "premultiply", colorSpaceConversion: "none", resizeQuality: "high",
      resizeWidth: Math.max(1, Math.round(page.width * k)), resizeHeight: Math.max(1, Math.round(page.height * k)),
    });
    const texture = new spine.GLTexture(ctx, bitmap);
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
    gl.viewport(0, 0, side, side);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT);
    renderer.begin();
    renderer.drawSkeleton(skeleton, true);
    renderer.end();
    if (first) {
      first = false;
      canvas.parentElement?.classList.add("animated");
    }
  };
  const dispose = (): void => {
    cancelAnimationFrame(frame);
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
