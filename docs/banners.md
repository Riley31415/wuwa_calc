# banners
How a resonator gets its art: the static banner, the animated set, and the tools that fetch and
prepare both. Read before adding art for a new resonator or changing how either is shown.

# what the page shows
- static banner: `res/banners/<id>.webp`, 1920 wide, listed in `BANNER_ART` (`src/page/ui/banners.ts`).
  The banner tabs above the table use it, and so does a team page's backdrop where there is no animated set
- animated set: `res/animated/<id>/`, listed in `ANIMATED_ART` with its stage's place on its banner
  (`[x, y, w, a]`: left and top over the banner's width and height, side over its width, the banner's width
  over its height). The stage is the square the player draws a set in, framed around its setup pose. A set
  plays only over its plate: one with no banner (so no plate) isn't listed, and the page doesn't play it
- a team page's backdrop (`detail.ts` `showBackdrop`, `banners.ts` `backdropArt`) loads in two steps:
  1. the plate as the backdrop's image with `firstframe.webp` on the stage, both held back until both are in
     (`.backdrop.waiting`), so the plate never shows with its hole empty. A resonator with no set gets their
     banner instead. team.html's head script does the same from the first paint, off what the page kept for
     that team code (`keepBackdrop`)
  2. the player (`src/page/detail/backdropanim.ts`) takes over from the first frame once it has drawn one
- the player draws the plate under the stage into its own canvas and lays the set over it in linear light, as
  the game does. Its glows are additive: a see-through canvas left the browser to add that light in sRGB,
  which lifts a glow's faint tail into a hard-edged shape (Hiyuki's wisps, Dec 11 2026); the banner shows them
  faint, as the player now does
  - `skel.skel`, `atlas.atlas`: Spine 4.1, as the client has them (the atlas's page renamed `texture.webp`)
  - `texture.webp`: the atlas page, shrunk to what the player's 640 canvas draws (the atlas keeps the
    full size; the player reads UVs off that)
  - `firstframe.webp`: the idle's frame 0 as the player draws it over the plate, 640 square, opaque: on the
    stage until the canvas draws, which then shows the same frame. Off the plate's edges it is black,
    outside the window
  - `plate.webp`: the banner with the set painted out (`setup.py fit`), the backdrop's image
- framing, "always center stage" (index.css `.backdrop`, container units), the same for a banner and a set: its
  subject centred across what shows (the backdrop runs 16px past the window on every side for its blur's rim, and
  <main>'s scrollbar, `--sbw`, covers the right: the middle of what's left), the art grown only as far as that
  needs for neither side to come inside the backdrop, so as much of its height shows as can. Down, the art is
  centred, its extra height cut evenly off the top and bottom. Nothing outside the banner ever shows, and the
  further the subject sits from the art's middle across, the closer it frames (Anna and Encore, ~0.65 across:
  about 1.4–1.5× a 16:9 window's cover)
  - the subject (`--fx`, over the art's width; `bannerFocus` in `banners.ts`): a set's stage centre (`x + w / 2`
    of its `ANIMATED_ART` entry), else `BANNER_FOCUS` (the convene selector banners: their character layer's alpha
    centroid), else the middle (the Rovers' pair and Calcharo stand roughly centred)
  - a banner with no set is taken as 16:9 (`--a`'s default); every one is
- where the stage goes: `ANIMATED_ART`'s `[x, y, w, a]` is compiled into the bundle. `backdropArt` hands it
  to `showBackdrop`, which sets it on the backdrop as `--x --y --w --a`; the CSS above lays the art and the
  stage from those, and the player reads the same four to draw the right part of the plate. Each team code's
  backdrop (art, set folder, those four) is kept in localStorage (`wuwa.backdrops`) for team.html's head
  script. `tools/banners/fit/fit.json` is never read by the site
- no ground colour on the page: a set's mean colour (`sets.json`) is for animtest.html's comparison only

# sources
- static (each banner's own source: # banner sources): wuwalab,
  `https://wuwalab.com/images/characters/{hero|splash}/<slug>.webp`. Hero art is taken
  first, splash second, and never a piece wuwalab credits to an artist (`art.heroCredit` / `art.splashCredit`
  on `api.wuwalab.com/api/app/characters/<slug>`). A kit wuwalab hasn't published (`registered: false`) has
  no per-character page; its card on the character list carries the one credit. The Rovers go by slug
  (`roveraero`, `roverelectro`, `roverspectro`, `roverhavoc`): wuwalab's ids for them are the other gender's
- static, from the client (1213 Anna, 1513 Lucielle): not key art but the convene screen, rendered: the set's
  convene idle at frame 0 over its convene backdrop (`T_LuckdrawBg<name>_R`), the set placed and scaled as its
  `UiItem_LuckdrawRole<name>` prefab lays it out (`../wuwa_extract` `scripts/lgui_prefab.py`). The extract viewer
  draws it as its default convene frame: `viewer/?set=spine/<folder>&side=2160&still=1`, the canvas
  (3840×2160) scaled to 1920×1080 (Lanczos) and saved as WebP q80 like the others. No name text or UI. The
  game puts the character right of centre (its UI goes on the left), and the set runs past the screen's edges
- static, from the client (four of the standard five: 1104 Lingyang, 1203 Encore, 1405 Jianxin, 1503 Verina; 1301
  Calcharo keeps his wuwalab hero art, which has its own background): the standard selector's convene screen
  (GachaViewInfo rows 41–45 and 51–55, Type 6), composited by `../wuwa_extract` `scripts/selector_banner.py
  T_LuckdrawBg<nn> <name> <id>.webp`. They have no Spine set; the screen is flat layers, in
  `UiItem_LuckdrawPixF`'s order:
  1. a backdrop covering the 1920×1080 frame, centred. The game's own (`UnderBgTexturePath`: `T_LuckdrawBg07`, a
     flat grey; `T_LuckdrawBg04` in the older rows) left a grey band down the left, so each takes another of the
     client's generic convene backdrops (`Common/Image/BgCgBig/T_LuckdrawBg<nn>`), picked by hand to its art:

     | id | resonator | `<name>` | backdrop |
     |---|---|---|---|
     | 1104 | Lingyang | Lingyang | `T_LuckdrawBg53` (ice blue) |
     | 1203 | Encore | Anke | `T_LuckdrawBg54` (crimson) |
     | 1405 | Jianxin | Jianxin | `T_LuckdrawBg52` (sea green) |
     | 1503 | Verina | Weilinai | `T_LuckdrawBg03` (deep green) |

  2. `T_LuckdraRole<name>Bg` (`ContentTextureBgPath`) on `TexRolePixA`, then `T_LuckdraRole<name>`
     (`ContentTexturePath`) on `TexRolePixB`: both centred 371.5 right of the screen's centre on the prefab's
     2560×1440 root (decoded by `scripts/lgui_prefab.py`). `UpRoleGachaPoolItem.js` sizes each from its texture:
     taken at the imported 2048 (the size the prefab lays them out at), which at 1920 wide is the cooked 1536,
     pixel for pixel
  3. no name text (`TextTexture`), effects or UI. WebP q80 like the others
- animated: the game client's luckdraw (convene banner) Spine sets, extracted in `../wuwa_extract` (its README):
  `out/spine/<folder>/` holds each set's `.skel`, `.atlas` and one `.png` page. The folder is the client's name for
  the character (`C_Xin_01` is 1311 Hsin, `C_Lucy_1` 1511, `C_Rebecca_1` 1308); its convene config links them
  (gacha row -> `GachaSpineItem_*` -> prefab -> folder; wuwa_extract `scripts/make_sets.py`). `sets.json` keeps
  each set's folder (`client`). The client cooks its pages at 6144 wide (3072 for the newest: 1212, 1213, 1311,
  1312, 1413, 1512, 1513), past every shrunk width (the widest is 1410's 3785)
- fetch with curl: Python's own certificate store rejects api.wuwalab.com

# banner sources (Dec 11 2026)
Static: where `res/banners/<id>.webp` came from, checked against wuwalab's current pieces (1920×1080 unless
noted). Animated: the client folder of `res/animated/<id>/` (`sets.json` `client`).

| id | resonator | static banner | animated set |
|---|---|---|---|
| 1104 | Lingyang | standard selector (# sources) | - |
| 1105 | Zhezhi | wuwalab hero (`zhezhi`) | client `C_ZheZhi_01` |
| 1107 | Carlotta | wuwalab hero (`carlotta`) | client `C_KeLaiTa_01` |
| 1108 | Hiyuki | wuwalab hero (`hiyuki`) | client `C_FeiXue_01` |
| 1109 | Lucilla | wuwalab hero (`lucilla`) | client `C_LuoSeLa_01` |
| 1110 | Suisui | wuwalab hero (`suisui`) | client `C_SuiSui_01` |
| 1203 | Encore | standard selector (# sources) | - |
| 1205 | Changli | wuwalab hero (`changli`) | client `C_ChangLi_01` |
| 1206 | Brant | wuwalab hero (`brant`) | client `C_BuLanTe_01` |
| 1207 | Lupa | wuwalab hero (`lupa`) | client `C_LuPa_01` |
| 1208 | Galbrena | wuwalab hero (`galbrena`) | client `C_JiaBeiLiNa_1` |
| 1209 | Mornye | wuwalab hero (`mornye`) | client `C_MoNing_1` |
| 1210 | Aemeath | wuwalab hero (`aemeath`) | client `C_AiMiSi_1` |
| 1211 | Denia | wuwalab hero (`denia`) | client `C_DaNiYa_01` |
| 1212 | Jingran | wuwalab splash (`jingran`), 1600×900 | client `C_JingRan_01` |
| 1213 | Anna | convene render (# sources) | client `C_AnNa_01` |
| 1301 | Calcharo | wuwalab hero (`calcharo`) | - |
| 1302 | Yinlin | wuwalab hero (`yinlin`) | client `C_YinLin_01` |
| 1304 | Jinhsi | wuwalab hero (`jinhsi`) | client `C_JinXi_1` |
| 1305 | Xiangli Yao | wuwalab hero (`xiangliyao`) | client `C_XiangLiYao_01` |
| 1306 | Augusta | wuwalab hero (`augusta`) | client `C_AoGuSiTa_01` |
| 1308 | Rebecca | wuwalab hero (`rebecca`) | client `C_Rebecca_1` |
| 1309 | Electro Rover | wuwalab splash (`roverelectro`), 1600×900 | - |
| 1311 | Hsin | wuwalab splash (`hsin`), 1600×900 scaled up | client `C_Xin_01` |
| 1312 | Suoming | wuwalab hero (`suoming`) | client `C_SuoMing_01` |
| 1404 | Jiyan | wuwalab hero (`jiyan`) | client `C_JiYan_01` |
| 1405 | Jianxin | standard selector (# sources) | - |
| 1406 | Aero Rover | wuwalab splash (`roveraero`), 1600×900 | - |
| 1407 | Ciaccona | wuwalab hero (`ciaccona`) | client `C_XiaKong_01` |
| 1409 | Cartethyia | wuwalab hero (`cartethyia`) | client `C_KaTiXiYa_01` |
| 1410 | Iuno | wuwalab hero (`iuno`) | client `C_YouNuo_01` |
| 1411 | Qiuyuan | wuwalab hero (`qiuyuan`) | client `C_QiuYuan_1` |
| 1412 | Sigrika | wuwalab hero (`sigrika`) | client `C_XiGeLiKa_1` |
| 1413 | Qingxiao | wuwalab hero (`qingxiao`) | client `C_QingXiao_1` |
| 1501 | Spectro Rover | wuwalab hero (`roverspectro`) | - |
| 1503 | Verina | standard selector (# sources) | - |
| 1505 | Shorekeeper | wuwalab hero (`shorekeeper`) | client `C_ShouAnRen_01` |
| 1506 | Phoebe | wuwalab hero (`phoebe`) | client `C_FeiBi_01` |
| 1507 | Zani | wuwalab hero (`zani`) | client `C_ZanNi_01` |
| 1508 | Chisa | wuwalab hero (`chisa`) | client `C_QianXiao_1` |
| 1509 | Lynae | wuwalab hero (`lynae`) | client `C_LinNai_1` |
| 1510 | Luuk Herssen | wuwalab hero (`luukherssen`) | client `C_LuHesi_1` |
| 1511 | Lucy | wuwalab hero (`lucy`) | client `C_Lucy_1` |
| 1512 | Lily | wuwalab hero (`lily`) | client `C_LiLi_01` |
| 1513 | Lucielle | convene render (# sources) | client `C_LuXiEr_01` |
| 1603 | Camellya | wuwalab hero (`camellya`) | client `C_Chun_01` |
| 1606 | Roccia | wuwalab hero (`roccia`) | client `C_LuoKeKe_01` |
| 1607 | Cantarella | wuwalab hero (`cantarella`) | client `C_KanTeLeiLa_01` |
| 1608 | Phrolova | wuwalab hero (`phrolova`) | client `C_FuLuoLuo_01` |
| 1610 | Xuanling | wuwalab hero (`xuanling`) | client `C_XuanLing_1` |

# adding a resonator
`tools/banners/setup.py` runs every step; each also runs on its own (see its docstring).

1. the set exported in `../wuwa_extract` (its README), and `python tools/dev.py` running (the still and frame
   steps drive the shipped player through it)
2. `python tools/banners/setup.py all <id>:<folder>`: banner, set, measure, shrink, still, fit, frame
3. add what it prints to `src/page/ui/banners.ts`: the id to `BANNER_ART`, `[id, [x, y, w, a]]` to
   `ANIMATED_ART`. A set needs its banner: with none there is no plate, and it isn't listed. A banner with no set
   whose subject is off the middle gets its centre in `BANNER_FOCUS`
4. check it in `tools/banners/animtest.html?id=<id>` (it lists every set in `sets.json`)

The fit step needs `opencv-python-headless` (and fetches LaMa, ~90 MB, into `models/` on first use); the
frame step needs python playwright.

# tools/banners/
- `setup.py`: the steps
  - `banner`: the static banner, as in # sources
  - `set`: the animated set, as in # sources (`<id>:<folder>`, or a plain id for the folder in `sets.json`), its
    full-size page also kept in `full/<id>.webp`. It overwrites the set's shipped files
  - `measure`: `measure.cjs` reads each set's setup pose (bounds and texels per skeleton unit, the
    player's `texelsPerUnit`) into `sets.json`
  - `shrink`: `texture.webp` = the full page at half the width where a 1280 canvas draws the lower-quartile
    density 1:1, resampled premultiplied
  - `still`: the set's setup pose (every attachment, so the plate's hole covers all the idle shows) as the
    player draws it, 1280 square off the full page, through animtest (`behind=ground&full=1&side=1280&pose=setup`)
    over black and over white: alpha is the ground's share of each pixel in linear light, colour what's left.
    Glows come out as light, with no solid behind them, as the player draws them
  - `fit`: the set's still matched to its banner (SIFT, RANSAC, scale and shift only) into `fit/fit.json`
    (`place` is the `ANIMATED_ART` entry), and the plate: see # plates
  - `frame`: the player's first frame read off its canvas over the plate (animtest `behind=plate`), saved
    opaque as `firstframe.webp` (~2 s a set); and the ground colour, the OKLab mean of the still's solid
    pixels, into `sets.json`. A set with no plate gets its ground only. `--dry` prints the ground and writes
    nothing
- `measure.cjs`: run by `setup.py`; loads `vendor/spine-webgl.min.js` in node
- `animtest.html`: the player on one set, with the shipped look plus what it could be (below)
- `sets.json`: the shrunk width, the full-res canvas side (the sharpest tenth at 1:1, at most 4096) and the
  ground colour per set
- `full/`: the full-size pages, rebuilt by `set`. `animtest.html`'s full-res mode draws them
- `fit/`: `fit.json`, a few KB: what animtest.html lays a set out by. The site never reads it
- `still/`: each set's setup-pose still, rebuilt by `still`: what `fit` matches to the banner and `frame` takes
  the ground colour from. The site never reads it
- `models/`: `lama.onnx`, ~90 MB, re-downloadable
- `full/`, `still/` and `models/` are in .gitignore. The rest is committed, and GitHub Pages serves the branch as
  committed: a committed file here is public, though no page of the site loads it

# plates
`plate.webp` is the banner with the animated set's footprint painted out, so the set plays over a
background with no second copy of itself.
- the hole: the still's alpha (over 8 of 255) placed by the fit, dilated 12 px (an ellipse) past its glow
- LaMa (Apache-2.0, the OpenCV model zoo's ONNX export, run by `cv2.dnn`, 512x512) over the whole banner
  at 512 wide, mirrored top and bottom to a square. The hole is mirrored with it, or LaMa reads the
  mirrored character as art to continue
- LaMa collapses to a dark grey deep in a large hole (Changli, Zhezhi, Ciaccona: a grey slab on misty art).
  There its low frequencies (Gaussian, sigma 12 at 512 wide) give way, from none at the edge to all 24 px in,
  to a membrane of the art around the hole: push-pull, the known pixels averaged down by halves until none is
  missing, each level filling the next up. LaMa's detail fades out over the next 40 px, where the set always
  covers the plate (its detail there is the collapse's mottling). Tried and dropped: a median Lab shift (the
  ring's a, b; with L it darkened Hiyuki's sky), TELEA-spreading the ring (dragged ribbons in), peeling the
  hole outside-in, zeroing the hole in LaMa's input (the export masks it already), capping the detail at the
  art's roughness. A dark sky beside a pale arch (Phoebe, 1506) fills pale where LaMa had kept it dark
- again at 1024 wide on the hole's rim (64 px in from its edge) in overlapping 512 tiles, the first pass
  standing in as art further in: detail where the art around the hole informs it, which is also where the
  set's motion uncovers it
- feathered in over the hole's edge (Gaussian, sigma 4), the banner's own pixels kept outside
- ~30 s a set on CPU; the old fill (TELEA alone) smeared flat colour

# animtest.html
- Behind: the plate (shipped), the raw banner (the set beside its own copy where it moves), or the
  ground (the set's mean colour, for comparison: the page has none)
- Frame: center stage within right banner (the art's right edge kept while the subject stays at or right of the
  centre, then the subject centred; `bannerFocus` read off `dist/`), center stage, attach bottom (the stage
  covering the window, the banner scaled around it, its edges bare where the banner is narrower), center banner
  (the banner covering the window centred, the set on its fit), or always center stage (shipped, as in # what the
  page shows; the subject, a stage's centre or a banner's `bannerFocus`, centred across: the art grown only as far
  as that needs for neither side to come inside the window, so as much of its height shows as can; down, the art
  centred, its extra height cut evenly off the top and bottom. The further the subject sits from the middle
  across, the closer it frames). Anchor doesn't apply to it
- Anchor: the art's bottom edge at the window's bottom (shipped), or centred (the old page)
- Textures: shipped, or full res from `full/`
- URL only: `side=<px>` sets the canvas's side, `pose=setup` holds the setup pose (both for `setup.py still`)
- Set: hidden shows the plate alone
- Who: the sets, then each `BANNER_ART` id with no set (1301 Calcharo, ...), shown as the page shows them: the
  banner alone, bottom-anchored

# banner and set, compared (the first 37 pairs, Dec 2026)
- the same art: every id with both fits by scale (1.06–1.92) and shift alone, rotation under 0.03°,
  82–98% of matches inliers. The still and `firstframe.webp` share the stage's frame, so one
  fit places both
- different grading: the banners carry a final bloom and colour pass the Spine pages lack. A median 89% of
  the still's solid pixels land within 24 levels of the banner (worst: 1410, 57%; 1505–1507, 73–75%). It
  shows as a tonal seam at the cutout's edge, mostly lost under the blur
- the banner is the tighter crop. It cuts up to 37% of the cutout (1508), and in every set the cutout runs
  86–453 of 1280 px past the banner's bottom edge (more ground under the feet). Under the shipped centred
  stage, 26 of 37 banners leave part of a 16:9 window bare (usually the right edge). Frame: center banner with
  Anchor: banner's bottom edge reproduces the banner's composition and covers the window; center stage within
  right banner keeps it whole as far as the window allows
- little background to extract: the cutout covers 55–87% of its banner. The plate is real art only in an
  outer band and painted in (# plates) inside, which shows only where the idle moves off the setup pose.
  The raw banner shows a frozen double of those parts there instead

# coverage (Dec 11 2026, 59 resonators)
- both: 42 (1213 Anna and 1513 Lucielle all from the game client, their banners rendered: # sources)
- static only, no animated set: 1104 Lingyang, 1203 Encore, 1405 Jianxin and 1503 Verina (the standard
  selector, # sources), 1301 Calcharo, 1309 Electro Rover, 1406 Aero Rover, 1501 Spectro Rover. The client has no
  luckdraw set for them (no `UiItem_LuckdrawRole*` prefab)
- animated only: none. 1302 Yinlin, 1305 Xiangli Yao and 1404 Jiyan got their hero art on Dec 11. They're
  unpublished on wuwalab, with no credit on their cards, and each fits its animated set (the same official art)
- neither:
  - 1103 Baizhi: his banner (wuwalab art) was taken out on Dec 11 2026
  - uncredited art on wuwalab: 1601 Taoqi (added in 05a6e29, removed in dafc50d)
  - credited art only: 1102 Sanhua (Kuroduki), 1204 Mortefi (荒火燎原), 1307 Buling (Likeer), 1402 Yangyang
    (Rafa), 1602 Danjin (mento)
  - unpublished on wuwalab, no credit on the card: 1403 Aalto (hero and splash), 1604 Havoc Rover
    (splash only, 1600×900)
