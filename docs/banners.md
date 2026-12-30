# banners
How a resonator gets its art: the static banner, the animated set, and the tools that fetch and prepare both.

# what the page shows
- `assets/webp/banners/`, a folder per source, with `drip/` and `posters/` in `assets/raw/banners/`
  ([assets.md](assets.md)):
  - `drip/<id>.webp`: the official 16:9 drip art, 1920 wide. Anna's, Lucielle's, Amethyst's,
    Cairn's and the Waybreaker's have their name printed on
  - `drip/<id>_alt.webp`: a fan piece, the preview's art only where there is no drip art (# alt art)
  - `posters/<id>.webp`: the official portrait poster, name and logo printed on, up to 1080 wide: everyone but the
    Rovers and the Waybreaker
  - `static/<id>/`: the five standard resonators, who have no animated set: `art.webp`, their see-through convene art,
    laid over `backdrop.webp`, a convene backdrop, both the whole 1920×1080 screen (# sources)
  - `animated/<id>/`: the game's Spine set, with the `plate.webp` and `firstframe.webp` made for it (below)
  - `preview/<id>@<scale>x.webp`: made for the resonators page (`web/src/resonators.ts`), which shows them at
    360×90: cut at exactly that, 1.5× and 2×, so the browser never has to shrink one far, which blurs it
- the full banner (`bannerLayers`, ids in `BANNER_ART`, `web/src/ui/banners.ts`): the drip art, or the static one for
  the ids in `STATIC_BANNER` (no drip art). A team page's backdrop uses it where
  there is no animated set
- a preview is cut by `python extract/banners/preview.py [id ...]` from the drip art, else the alt art, else
  the static one, else the poster, a lettered one cropped past its name (`PAST_NAME`). Its `FACES` table, set by hand,
  holds where each face is, whether its eyes land 1/3 or 2/3 down, and how much of the art's width shows
- animated set: `assets/webp/banners/animated/<id>/`, listed in `ANIMATED_ART` with its stage's place on its banner
  (`[x, y, w, a]`: left and top over the banner's width and height, side over its width, the banner's width
  over its height). The stage is the square the player draws a set in, framed around its setup pose. A set
  plays only over its plate: one with no banner (so no plate) isn't listed, and the page doesn't play it
- a team page's backdrop (`detail.ts` `showBackdrop`, `banners.ts` `backdropArt`) loads in two steps:
  1. the plate as the backdrop's image with `firstframe.webp` on the stage, both held back until both are in
     (`.backdrop.waiting`), so the plate never shows with its hole empty. A resonator with no set gets their
     banner instead. team.html's head script does the same from the first paint, off what the page kept for
     that team code (`keepBackdrop`)
  2. the player (`web/src/detail/backdropanim.ts`) takes over from the first frame once it has drawn one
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
  backdrop (art, set folder, those four) is kept in localStorage (`wuwa.backdroplayers`) for team.html's head
  script. `extract/banners/fit/fit.json` is never read by the site
- no ground colour on the page: a set's mean colour (`sets.json`) is for animtest.html's comparison only

# sources
- static (each banner's own source: # banner sources): wuwalab,
  `https://wuwalab.com/images/characters/{hero|splash}/<slug>.webp`. Hero art is taken
  first, splash second, and never a piece wuwalab credits to an artist (`art.heroCredit` / `art.splashCredit`
  on `api.wuwalab.com/api/app/characters/<slug>`). A kit wuwalab hasn't published (`registered: false`) has
  no per-character page; its card on the character list carries the one credit. The Rovers go by slug
  (`roveraero`, `roverelectro`, `roverspectro`, `roverhavoc`): wuwalab's ids for them are the other gender's
- posters: the wiki's `<name> Card` (Xuanling's is `Yangyang Xuanling Card.jpg`), shrunk to 1080 wide, WebP q85. The
  wiki refuses a plain download: fetch it from a wiki page open in `browse.py`'s Chrome
- the Waybreaker's drip art (7101) is the wiki's `Strider Mechsuit.png`, its official announcement, name printed on
- `amethyst` and `cairn` are the reveal posts' art from the official X account (`x.com/Wuthering_Waves`, status
  2137745428397384088 and 2138107834902405476, fetched with `?format=jpg&name=orig`), name printed on, scaled to
  1920x1080. They go by name until they have an id: rename each to `<id>.webp` then, and `tools/assets.py` serves it
- Anna's and Lucielle's drip art (1213, 1513) is the wiki's `<name> Character Sheet.png`, name printed on. Their plates
  are painted from the convene screen instead (which the `fit` step renders as it needs it): the set's
  convene idle at frame 0 over its convene backdrop (`T_LuckdrawBg<name>_R`), the set placed and scaled as its
  `UiItem_LuckdrawRole<name>` prefab lays it out (wuwa_extract `export/convene/build/lgui_prefab.py`). No name text or
  UI. The game puts the character right of centre (its UI goes on the left), and the set runs past the screen's edges
- static, from the client (the standard five): the standard selector's convene art, which `static.py` renders through
  the extract viewer (`character/Role<name>`, past its entrance). Calcharo has wuwalab hero art too, which the site
  uses. The game's own backdrop (`T_LuckdrawBg07`, a flat grey; `T_LuckdrawBg04` in the older rows) left a grey band
  down the left, so each takes another of the client's generic ones, picked by hand to its art (`STANDARD` in
  `static.py`)
- animated: the game client's luckdraw (convene banner) Spine sets, extracted in `../wuwa_extract` (its README):
  `export/out/<build>/convene/spine/<folder>/` holds each set's `.skel`, `.atlas` and one `.png` page. The folder is the
  client's name for the character (`C_Xin_01` is 1311 Hsin, `C_Lucy_1` 1511, `C_Rebecca_1` 1308); its convene config
  links them (gacha row -> `GachaSpineItem_*` -> prefab -> folder; wuwa_extract `export/convene/build/make_sets.py`).
  `sets.json` keeps each set's folder (`client`). The client cooks its pages at 6144 wide (3072 for the newest: 1212,
  1213, 1311, 1312, 1413, 1512, 1513), past every shrunk width (the widest is 1410's 3785)
- fetch with curl: Python's own certificate store rejects api.wuwalab.com

# alt art
Nine fan pieces for 4.0, from the official fan account 鸣潮先行公约
(`https://www.bilibili.com/opus/1284604227005448290`, Dec 22 2026), scaled to 1920×1080.
- ids: 1213 Anna, 1512 Lily, 1513 Lucielle, whose previews use their drip art instead, as do `amethyst` and `cairn`. The unreleased
  go by name until they have an id: `april`, `cairn`, `gordia`, `iya`, `simulsys`, `amethyst`. The resonators page
  lists them grayed out, by the patch in `UNRELEASED` (`web/src/resonators.ts`), and not by attribute
- the post names no characters: they were told apart by eye. `amethyst` is matched to the textures of the client's
  `R2T1AimoxishiMd10011`
- artists, as the post lists them (it doesn't say who drew which): 九钱算六卦, -inoriac-, KANA酱, 大地寂寂, 来自异世界的雨,
  咸DOOOOOR, nomi同学, 華野, 若干爪. It says the works are authorized (for that post)

# banner sources (Dec 11 2026)
Static: where the full banner came from (`drip/`, or `static/` for the standard selector),
checked against wuwalab's current pieces (1920×1080 unless
noted). Animated: the client folder of `assets/webp/banners/animated/<id>/` (`sets.json` `client`).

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
| 1213 | Anna | wiki character sheet (# sources) | client `C_AnNa_01` |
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
| 1513 | Lucielle | wiki character sheet (# sources) | client `C_LuXiEr_01` |
| 1603 | Camellya | wuwalab hero (`camellya`) | client `C_Chun_01` |
| 1604 | Havoc Rover | wuwalab hero (`roverspectro`): all four Rovers share the piece | - |
| 1606 | Roccia | wuwalab hero (`roccia`) | client `C_LuoKeKe_01` |
| 1607 | Cantarella | wuwalab hero (`cantarella`) | client `C_KanTeLeiLa_01` |
| 1608 | Phrolova | wuwalab hero (`phrolova`) | client `C_FuLuoLuo_01` |
| 1610 | Xuanling | wuwalab hero (`xuanling`) | client `C_XuanLing_1` |

# adding a resonator
`extract/banners/setup.py` runs every step; each also runs on its own (# extract/banners/).

1. the set exported in `../wuwa_extract` (its README), and `python tools/dev.py` running (the fit and frame
   steps drive the shipped player through it)
2. `python extract/banners/setup.py all <id>:<folder>`: banner, set, shrink, fit, frame
3. add what it prints to `web/src/ui/banners.ts`: the id to `BANNER_ART`, `[id, [x, y, w, a]]` to
   `ANIMATED_ART`. A set needs its banner: with none there is no plate, and it isn't listed. A banner with no set
   whose subject is off the middle gets its centre in `BANNER_FOCUS`
4. add its line to `FACES` in `extract/banners/preview.py` and run that for the id
5. check it in `extract/banners/animtest.html?id=<id>` (it lists every set in `sets.json`)

The fit step needs `opencv-python-headless` (and fetches LaMa, ~90 MB, into `models/` on first use); the
frame step needs python playwright.

# extract/banners/
- `static.py [id ...]`: the standard five's `static/<id>/`, through the extract viewer, which it serves itself while
  it runs
- `setup.py`: the steps
  - `banner`: the static banner, as in # sources
  - `set`: the animated set, as in # sources (`<id>:<folder>`, or a plain id for the folder in `sets.json`), then
    `shrink`. It overwrites the set's shipped files
  - `shrink`: `measure.cjs` reads each set's setup pose (bounds and texels per skeleton unit, the
    player's `texelsPerUnit`) into `sets.json`; then `texture.webp` = the client's page at half the width where a 1280
    canvas draws the lower-quartile density 1:1, resampled premultiplied
  - `fit`: the set's still, matched to its banner (SIFT, RANSAC, scale and shift only) into `fit/fit.json`
    (`place` is the `ANIMATED_ART` entry); the plate: see # plates; and the ground colour, the OKLab mean of the still's
    solid pixels, into `sets.json`. A set with no banner gets its ground only
    - the still is the setup pose (every attachment, so the plate's hole covers all the idle shows) as the player draws
      it, 1280 square off the client's page, through animtest (`behind=ground&full=1&side=1280&pose=setup`) over black
      and over white: alpha is the ground's share of each pixel in linear light, colour what's left. Glows come out as
      light, with no solid behind them, as the player draws them
  - `frame`: the player's first frame read off its canvas over the plate (animtest `behind=plate`), saved
    opaque as `firstframe.webp` (~2 s a set)
- `client.py`: finds a set's files in wuwa_extract, in the newest build that has them. `dev.py` serves its page as
  `spine/<id>.png` through it
- `measure.cjs`: run by `setup.py`; loads `assets/spine-webgl.min.js` in node
- `animtest.html`: the player on one set, with the shipped look plus what it could be (below)
- `sets.json`: the shrunk width, the full-res canvas side (the sharpest tenth at 1:1, at most 4096) and the
  ground colour per set
- `fit/`: `fit.json`, a few KB: what animtest.html lays a set out by. The site never reads it
- `models/`: `lama.onnx`, ~90 MB, re-downloadable
- no step keeps an image but what the site ships: the rest is made in memory. `models/` is in .gitignore. The rest is
  committed, so it is public in the repo, though the site is published without it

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
  ground (the set's mean colour, for comparison: the page has none). Anna's and Lucielle's
  raw banner is their drip art, which their set doesn't line up with
- Frame: always center stage (shipped: # what the page shows; Anchor doesn't apply), center stage within right banner
  (the art's right edge kept while the subject stays at or right of the centre, then the subject centred), center
  stage, attach bottom (the stage covering the window, the banner scaled around it, its edges bare where the banner is
  narrower), center banner (the banner covering the window centred, the set on its fit)
- Anchor: the art's bottom edge at the window's bottom (shipped), or centred (the old page)
- Textures: shipped, or full res, the client's own page
- URL only: `side=<px>` sets the canvas's side, `pose=setup` holds the setup pose (both for `setup.py fit`)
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

# coverage
The table in # banner sources is every resonator with a banner. One with no animated set there has none in the client
(no `UiItem_LuckdrawRole*` prefab). No banner at all:
- uncredited art on wuwalab: 1601 Taoqi. Taken out: 1103 Baizhi
- credited art only: 1102 Sanhua (Kuroduki), 1204 Mortefi (荒火燎原), 1307 Buling (Likeer), 1402 Yangyang
  (Rafa), 1602 Danjin (mento)
- unpublished on wuwalab, no credit on the card: 1403 Aalto (hero and splash)

# peebs
`assets/raw/peebs` is by @yumetheyumyum, except: artist unknown 1206, 1207, 1409 (+_alt), 1410, 1506 (+_alt), 1508,
1508_alt_alt; artist's account deleted 1209, 1210, 1412, iris; 1207_christmas is by ChemX32.
- the Rovers' four ids show the female Rover. The male one's peeb and icon are kept in
  `assets/raw/unused/`, which `tools/assets.py` makes nothing from
- no page shows `scar` or `1207_christmas` yet
