# assets
What the site serves, the originals it is made from, and how to add one.

# layout
`assets/webp/` is what the site serves, with the few files there that are not WebP. `assets/raw/` has the originals and is never
published. `assets/spine-webgl.min.js`, the Spine runtime, is published beside them. paths are in `webp/` unless they start with `raw/`:

| path | what it holds | made from |
| --- | --- | --- |
| `resonators/<id>.webp`, `weapons/`, `echoes/` | 80 px icons, shown at 20 to 36 | the 256 px ones in `raw/` |
| `resonators/80/`, `resonators/160/` | the tier list's portraits, at 1x and 2x. the Rovers' are other art than their icons | by hand |
| `sonatas/<id>.webp` | 76 px icons | by hand |
| `peebs/<id>.webp` | the peeb icons, as large as their originals | `raw/peebs/` |
| `gifs/` | the loading and error animations as WebP. two stay `.gif`: `phrolova-syndrome`, twice the size as WebP, and `phrolova-cooking-upscale`, for link embeds | `raw/gifs/` |
| `banners/animated/`, `static/`, `preview/` | [banners.md](banners.md) | [banners.md](banners.md) |
| `banners/drip/` | the full banner of those with no animated set | `raw/banners/drip/` |
| `fonts/`, `favicon.png`, `icon_unknown.webp` | the font, the tab's icon, the icon of anything without one | by hand |
| `raw/banners/drip/`, `raw/banners/posters/` | the full-size art previews and plates are cut from: [banners.md](banners.md) | |
| `raw/unused/` | nothing asks for these | |

# adding one
put the original in its folder of `raw/`, then run `python tools/assets.py`: it remakes every file made from `raw/`, in about
30 seconds. an icon only needs its original there under the game's id.

# what a page downloads
- icons and portraits load as they near the view (`loading="lazy"`), and so do the resonators page's previews (`resonators.ts`)
- with banners off a team page downloads none of its banner. switching them on does (`redrawBackdrop`)
