# banners
How a resonator gets its art: the static banner, the animated set, and the tools that fetch and prepare both.

# what the page shows
- `assets/webp/banners/`, a folder per source, with `drip/`, `alt/` and `skins/` in `assets/raw/banners/`
  ([assets.md](assets.md)):
  - `drip/<id>.webp`: the official 16:9 drip art, 1920 wide. Anna's, Lucielle's, Amethyst's,
    Cairn's and the Waybreaker's have their name printed on
  - `alt/<id>.webp`: a piece picked by hand, used only where there is no drip art: the 4-stars' and the unreleased's
    (# alt art)
  - `static/<id>/`: the five standard resonators, who have no animated set: `art.webp`, their see-through convene art,
    laid over `backdrop.webp`, a convene backdrop, both the whole 1920×1080 screen (# sources)
  - `animated/<id>/`: the game's Spine set, with the `plate.webp` and `firstframe.webp` made for it (below)
  - `skins/<id>.webp` in `raw/`: the outfit's share scene, which its plate and preview are cut from (# sources)
  - `skins/<id>/`: the same as `animated/<id>/`, made from an outfit's set. It plays only for a resonator with none in
    `animated/`, and on a team page only where no other member's banner would show (or they are the main DPS)
  - `preview/<id>@<scale>x.webp`: made for the resonators page (`web/src/resonators.ts`), which shows them at
    270×90: cut at exactly that, 1.5× and 2×, so the browser never has to shrink one far, which blurs it
- the full banner (`bannerLayers`, ids in `BANNER_ART`, `web/src/ui/banners.ts`): the drip art, or the static one for
  the ids in `STATIC_BANNER` (no drip art). A team page's backdrop uses it where
  there is no animated set
- a preview is cut by `python tools/banners/preview.py [id ...]` from the drip art, else the alt art, else
  the static one, a lettered one cropped past its name (`PAST_NAME`). Its `FACES` table, set by hand,
  holds where each face is, whether its eyes land 1/3 or 2/3 down, and how closely the art is zoomed
- animated set: `assets/webp/banners/animated/<id>/`, listed in `ANIMATED_ART` (`skins/` in `SKIN_ART`) with its stage's place on its banner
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
  script. `tools/banners/fit/fit.json` is never read by the site
- no ground colour on the page: a set's mean colour (`sets.json`) is for animtest.html's comparison only

# sources
- static (each banner's own source: # banner sources): wuwalab,
  `https://wuwalab.com/images/characters/{hero|splash}/<slug>.webp`. Hero art is taken
  first, splash second, and never a piece wuwalab credits to an artist (`art.heroCredit` / `art.splashCredit`
  on `api.wuwalab.com/api/app/characters/<slug>`). A kit wuwalab hasn't published (`registered: false`) has
  no per-character page; its card on the character list carries the one credit. The Rovers go by slug
  (`roveraero`, `roverelectro`, `roverspectro`, `roverhavoc`): wuwalab's ids for them are the other gender's
- skins, from the client: the set is `convene/spine_skin/<folder>/` of the data export, and its banner the outfit's share
  scene, `T_RoleSkinShare<name>` (`UiPhotograph/Image/SkinShare/`), 2560×1440 with no lettering, kept in `raw/`'s `skins/`. The
  scene stands on a plain gradient, so its plate is that gradient (the data export's `docs/calc/banners.md` # Plates).
  Eleven outfits have both; only Sanhua's (1102) is used, the one resonator with an outfit's set and none of their own
- the Waybreaker's drip art (7101) is the wiki's `Strider Mechsuit.png`, its official announcement, name printed on
- `amethyst` and `cairn` are the reveal posts' art from the official X account (`x.com/Wuthering_Waves`, status
  2137745428397384088 and 2138107834902405476, fetched with `?format=jpg&name=orig`), name printed on, scaled to
  1920x1080. They go by name until they have an id: rename each to `<id>.webp` then, and `tools/assets.py` serves it
- Anna's and Lucielle's drip art (1213, 1513) is the wiki's `<name> Character Sheet.png`, name printed on. Their plates
  are painted from the convene screen instead (which the `fit` step renders as it needs it): the set's
  convene idle at frame 0 over its convene backdrop (`T_LuckdrawBg<name>_R`), the set placed and scaled as its
  `UiItem_LuckdrawRole<name>` prefab lays it out (the data export's `export/convene/build/lgui_prefab.py`). No name text or
  UI. The game puts the character right of centre (its UI goes on the left), and the set runs past the screen's edges
- static, from the client (the standard five): the standard selector's convene art, which the data export's `static.py` renders through
  its viewer (`character/Role<name>`, past its entrance). Calcharo has wuwalab hero art too, which the site
  uses. The game's own backdrop (`T_LuckdrawBg07`, a flat grey; `T_LuckdrawBg04` in the older rows) left a grey band
  down the left, so each takes another of the client's generic ones, picked by hand to its art (`STANDARD` in
  `static.py`)
- animated: the game client's luckdraw (convene banner) Spine sets, extracted by the data export (its README):
  `export/out/<build>/convene/spine/<folder>/` holds each set's `.skel`, `.atlas` and one `.png` page. The folder is the
  client's name for the character (`C_Xin_01` is 1311 Hsin, `C_Lucy_1` 1511, `C_Rebecca_1` 1308); its convene config
  links them (gacha row -> `GachaSpineItem_*` -> prefab -> folder; `export/convene/build/make_sets.py` there).
  `sets.json` keeps each set's folder (`client`). The client cooks its pages at 6144 wide (3072 for the newest: 1212,
  1213, 1311, 1312, 1413, 1512, 1513), past every shrunk width (the widest is 1410's 3785)
- fetch with curl: Python's own certificate store rejects api.wuwalab.com

# alt art
Sanhua's preview is cut from her outfit's scene (`skins/`). The other 4-stars' are the pieces wuwalab shows, its hero files at
up to 1920 wide. The menu credits and links each one but the two official ones (`ART_BY`, `web/src/ui/sitemenu.ts`):

| id | resonator | artist | original post |
|---|---|---|---|
| 1103 | Baizhi | official | x.com/wuthering_waves/status/1791302623892488642 (wuwalab's copy has no lettering) |
| 1106 | Youhu | 若干爪 | xiaohongshu.com/explore/671a14510000000024014d20 |
| 1202 | Chixia | Helsura | weibo.com/3133912783/OfAXm8FuR (commissioned by the game, 6300 wide there) |
| 1204 | Mortefi | 荒火燎原 | weibo.com/5099044171/NorPZBnaJ, pixiv 122576595 (3840 wide) |
| 1303 | Yuanwu | huan_shi_tian_tong | x.com/VVVVsook/status/1732353672787706137 |
| 1307 | Buling | Likeer | weibo.com/7703220250/QhSNWz26L |
| 1402 | Yangyang | Rafa | bilibili.com/opus/1203583841530281984 (guest art, 2nd anniversary) |
| 1403 | Aalto | setora_q | pixiv 122817621 (Encore cropped off) |
| 1504 | Lumi | official, kurohush | x.com/Wuthering_Waves/status/1854707406984319350 |
| 1601 | Taoqi | ttk | x.com/kirinottk/status/1793548029603336639 |
| 1602 | Danjin | mento | x.com/ment502/status/1773675644536213908 |

They were found by matching the picture against Danbooru's posts of the character
(`danbooru.donmai.us/posts.json?tags=<name>_(wuthering_waves)`), whose `source` is the original post.

The four Rovers share one piece, `rover.webp`, for their previews and team pages: wuwalab's hero for `roverspectro`, the
1.4 Game Awards art without its lettering. `rover_7days.webp` is unused: the official "7 days" launch countdown
(x.com/wuthering_waves/status/1790940245480870216, May 2024), lettering printed on.

Nine more are fan pieces for 4.0, from the official fan account 鸣潮先行公约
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
| 1102 | Sanhua | her outfit's share scene (`skins/`, # sources) | client `Sanhua`, in `skins/` |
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
| 1309 | Electro Rover | `alt/rover.webp` (# alt art) | - |
| 1311 | Hsin | wuwalab splash (`hsin`), 1600×900 scaled up | client `C_Xin_01` |
| 1312 | Suoming | wuwalab hero (`suoming`) | client `C_SuoMing_01` |
| 1404 | Jiyan | wuwalab hero (`jiyan`) | client `C_JiYan_01` |
| 1405 | Jianxin | standard selector (# sources) | - |
| 1406 | Aero Rover | `alt/rover.webp` (# alt art) | - |
| 1407 | Ciaccona | wuwalab hero (`ciaccona`) | client `C_XiaKong_01` |
| 1409 | Cartethyia | wuwalab hero (`cartethyia`) | client `C_KaTiXiYa_01` |
| 1410 | Iuno | wuwalab hero (`iuno`) | client `C_YouNuo_01` |
| 1411 | Qiuyuan | wuwalab hero (`qiuyuan`) | client `C_QiuYuan_1` |
| 1412 | Sigrika | wuwalab hero (`sigrika`) | client `C_XiGeLiKa_1` |
| 1413 | Qingxiao | wuwalab hero (`qingxiao`) | client `C_QingXiao_1` |
| 1501 | Spectro Rover | `alt/rover.webp` (# alt art) | - |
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
| 1604 | Havoc Rover | `alt/rover.webp` (# alt art) | - |
| 1606 | Roccia | wuwalab hero (`roccia`) | client `C_LuoKeKe_01` |
| 1607 | Cantarella | wuwalab hero (`cantarella`) | client `C_KanTeLeiLa_01` |
| 1608 | Phrolova | wuwalab hero (`phrolova`) | client `C_FuLuoLuo_01` |
| 1610 | Xuanling | wuwalab hero (`xuanling`) | client `C_XuanLing_1` |

# adding a resonator
the data export's `calc_export/banners/setup.py` runs every step; each also runs on its own (its `docs/calc/banners.md`).

1. the set exported by the data export (its README), and `python tools/dev.py` running with the data export found
   (`CLAUDE.md` says where it is looked for): the fit and frame steps drive the shipped player through it
2. `python -X utf8 -I calc_export/banners/setup.py all <id>:<folder>`: banner, set, shrink, fit, frame
3. add what it prints to `web/src/ui/banners.ts`: the id to `BANNER_ART`, `[id, [x, y, w, a]]` to
   `ANIMATED_ART`. A set needs its banner: with none there is no plate, and it isn't listed. A banner with no set
   whose subject is off the middle gets its centre in `BANNER_FOCUS`
4. add its line to `FACES` in `tools/banners/preview.py` and run that for the id
5. check it in `tools/banners/animtest.html?id=<id>` (it lists every set in `sets.json`)

The fit step needs `opencv-python-headless` (and fetches LaMa, ~90 MB, on first use); the
frame step needs python playwright.

# tools/banners/
- `preview.py [id ...]`: the resonators page's previews (# what the page shows)
- `animtest.html`: the player on one set, with the shipped look plus what it could be (below)
- `sets.json`: the shrunk width, the full-res canvas side (the sharpest tenth at 1:1, at most 4096) and the
  ground colour per set
- `fit/`: `fit.json`, a few KB: what animtest.html lays a set out by. The site never reads it
- all of it is committed, so it is public in the repo, though the site is published without it

what makes a set, its plate and its first frame is the data export's `calc_export/banners/` (its `docs/calc/banners.md`).

# animtest.html
- Behind: the plate (shipped), the raw banner (the set beside its own copy where it moves), or the
  ground (the set's mean colour, for comparison: the page has none). Anna's and Lucielle's
  raw banner is their drip art, which their set doesn't line up with
- Frame: always center stage (shipped: # what the page shows; Anchor doesn't apply), center stage within right banner
  (the art's right edge kept while the subject stays at or right of the centre, then the subject centred), center
  stage, attach bottom (the stage covering the window, the banner scaled around it, its edges bare where the banner is
  narrower), center banner (the banner covering the window centred, the set on its fit)
- Anchor: the art's bottom edge at the window's bottom (shipped), or centred (the old page)
- Textures: shipped, or full res, the client's own page, which only a dev server that finds the data export can serve: the button is off
  without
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
  outer band and painted in (the data export's `docs/calc/banners.md` # Plates) inside, which shows only where the idle moves off the setup pose.
  The raw banner shows a frozen double of those parts there instead

# coverage
The table in # banner sources is every resonator with a banner. One with no animated set there has none in the client
(no `UiItem_LuckdrawRole*` prefab). The 4-stars have no banner, only a preview (# alt art), but for Sanhua's outfit. Official
art of all twelve, unused: the client's share scenes, `T_RoleShare_<name>` (`Common/Image/BgCg/`), 2560×1440, their models
on one grey landscape

# peebs
`assets/raw/peebs` is by @yumetheyumyum, except: artist unknown 1206, 1207, 1409 (+_alt), 1410, 1506 (+_alt), 1508,
1508_alt_alt; artist's account deleted 1209, 1210, 1412, iris; 1207_christmas is by ChemX32.
- the Rovers' four ids show the female Rover. The male one's peeb and icon are kept in
  `assets/raw/unused/`, which `tools/assets.py` makes nothing from
- no page shows `scar` or `1207_christmas` yet
