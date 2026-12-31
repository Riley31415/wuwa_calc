# site
Building and serving the pages here, publishing them, and counting visits.

# commands
from `web/`, the only part with Node packages (`npm install` there once):
```
npm run build                  # check the types, then build the pages into web/dist/: about 10 seconds
npm run wasm                   # build engine/ into web/dist/wasm/, with its catalog
npm run precompute             # all of web/dist/, as published: test the Rust, solve the teams that changed, build the WASM and the pages
npm run solved                 # whether web/dist/ still matches engine/, data/ and web/src/
npm run check                  # the source rules: line length, file length, import cycles
npm run wrap                   # break the lines `check` finds too long
```
the Rust's own: [overview.md](engine/overview.md) # commands.

# dev server
`python tools/dev.py` (VS Code task "dev server") compiles, serves and hot-reloads at
http://127.0.0.1:8731/index.html. it also takes a port (`dev.py 9000`), `--serve-only` (no compilers)
and `--detach` (run in the background). it restarts itself in its own terminal when `dev.py` is saved or the process on its
port ends.

- logs: type errors in `web/dist/logs/tsc.log`, the bundler's in `web/dist/logs/esbuild.log`, the assets' in
  `web/dist/logs/assets.log`, the Rust's in `engine/target/cargo.log`
- nothing in it runs by the clock: Windows tells it of a change in the folders a page or the WASM is made from, never in
  `engine/target/`, whose thousands of files a build writes. a new source folder goes in its `WATCHED`. esbuild is run
  once for a change, as its own `--watch` scans all day
- the browser keeps the files and asks at each load whether they changed (`ETag`). only failed requests are logged
- it rebuilds the WASM, with the `quick` profile, when `engine/` or `data/` has changed, has then been still for a
  moment, and a page is open in front (it then listens to `/__reload`, the server's word of a change; a hidden tab does not).
  with none open it says in its output that a build is owed, and does it when one is: agents can save kits all day at no
  cost. about ten seconds from save to page, the first build longer
- the solves it serves are those of the last precompute; without one the pages solve their teams themselves
- the banner test page (`tools/banners/animtest.html`) can show a set's full-size textures where the server finds the data export
  (`CLAUDE.md` says where it is looked for). without it the server says so as it starts, and all else is the same
- the pages have to be served, not opened off disk: browsers block module imports on `file://`
- use `127.0.0.1` rather than `localhost`: the server binds IPv4 only, and on Windows `localhost` tries IPv6 first and
  stalls on every connection

# pages
each page in `web/src/` is an `.html` (`__BUILD__` standing for the build's stamp) and the `.ts` it loads: the comparison
table, one team, the tier list, every resonator by region, pull advice for an account, teams ranked by what an investment
adds. the last two are off the site for now: `DISABLED` in `web/build/pages.mjs`.

what there is to pick from, the catalog, is a file: `wasm/catalog.json`, which `catalog` in `web/build/solved.mjs` asks of the
WASM each time one is built, here and on the dev server, so the two always match. its `stamp` is the WASM's hash, and what a
browser solved itself is kept for as long as that stays. so a page draws without the engine, which is loaded at the first
question (`state/ask.ts`), or right after the catalog on the calculator and team pages, where one is sure to come. the
resonators page never loads it.

on a move between pages the nav's bar slides. the code and the catalog load meanwhile; what is heavy, reading the solves and
drawing, waits for `slideEnd` (`state/slide.ts`). reading the solves during the slide made the calculator's stutter.

the settings that hold on every page (icons, team backgrounds), the credits, the disclaimer and the Ko-fi button
are one box, `ui/sitemenu.ts`, which a page opens with the `#siteMenu` button of its nav and `wireSiteMenu`. Ko-fi's script
is asked for only when the box is first opened.
# publishing
a push to `main` runs `.github/workflows/deploy.yml`, which makes the site and puts it, with `assets/` but its `raw/`, on
GitHub Pages.

- a change to `engine/` or `data/` runs `npm run precompute`: the Rust tests, the release WASM, every team's solves and
  the pages. it starts from the `engine/target/` of the last such run, which makes compiling faster, and from its solves,
  so that only the teams the change can reach are solved again ([precompute.md](engine/precompute.md) # kept solves)
- the WASM, the dev server's too, is built with vector instructions (`engine/.cargo/config.toml`, which cargo reads only
  when run in `engine/`): the same answers, comparisons a few percent faster. a browser without them can't load it, but
  Chrome and Edge have them since 91, Firefox since 89 and Safari since 16.4, all older than what the pages' popovers
  need, so there is no second build
- any other push takes the solves and WASM of the last run that succeeded, and runs `npm run build` for the pages alone
- where a test fails, or a team has no valid build (it is named in the log), the deploy stops and leaves the site as it was
- the same commands work here, on the `web/dist/` the dev server builds into and serves. they write
  `web/dist/hashes.json`: for the engine's part and the pages' part, a hash of the sources and one of what was made from
  them. `npm run solved` checks them, and the deploy runs it before publishing
- the deploy's Rust version is `RUSTUP_TOOLCHAIN` in the workflow. the repo's Pages source has to be "GitHub Actions"

# visits
[GoatCounter](https://phrololab.goatcounter.com) counts visits, and nothing else: the `count.js` tag ends the `<head>` of
each page in `web/src/`. its `path` setting gives a page one row, however it is reached (`/team`, `/team.html`, any query);
a new page needs the tag with its own path. `count.js` skips local addresses, so the dev server is not counted.
