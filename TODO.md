
#
Ship the catalog as a built file	about 85 ms on every page load; pages with all solves shipped skip the 705 KB engine download	+48 KB gzip; catalog and WASM must be versioned together
Ship the precompute's plans to the page	first Mornye solve in WASM 181 ms to 75 ms	+2.2 kB gzip; touches precompute, web/kept/ and the page
Insights page sends the picks it already has	369 ms to 78 ms on the slowest team	a few lines; the page is currently disabled
Strip symbols, start with 32 MB of memory	download −5.2%, about 10 ms cold on traces	browser profiles lose function names
Warm-up in a second worker	next small request about 55 ms to 10–20 ms	needs checking in real browsers; do last


# llm
finish static pages
instead of damage optimizer, literally compute them all
test on free model agents

check if we can remove the gear optimizer part of the solver and literally just solve all combos now (and the shown one is the best ofc)

#
remove the MARKER system check tags, find a better name for Gear
move export scripts used from wuwa_extract into wuwa_calc. copy general use scripts used, so wuwa_calcs scripts do not depend on anything except a path to the client and/or client's extracted paks? idk plan the scheme first
input blueprint exporter system. first plan a scheme for how we can export them, simplifying them into our buff/state system in phrololab, and our input/input priority etc system and if we should change those.

# fixing custom and gaps
fix all kits.md gaps
move iris moe and wuwalab references to a credits/about page

# before final push
goatcounter
update push setting in github

# summon input
more realistic summon echoes

# themes
light mode or other themes/custom

# maybe api
add a stat/buff/kit/frame api
