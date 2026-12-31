#
wuwa ps optimize mcp tooling for agents match bnbs
make sure we can restart wuwa ps without closing+opening client

# website
full language support
animations for everything
create a "and X more supports..." button to show interchangeables
expand action row display tags for input: hold/release/press

#
clean up tools that should be in wuwa_extract vs this vs deleted

#
unify server sided buffs as a library shared with wuwa_server?

#
clean up Effect fields - not all gear needs all those field

# rotation optimizer
check if we can import real time to the same engine
use to search for fast rotations
check if we can disable features of teams to improve time

# llm
see "Phrololab LLM accessibility" old chat log
finish static pages
instead of damage optimizer, literally compute them all
test on free model agents
check if we can remove the gear optimizer part of the solver and literally just solve all combos now (and the shown one is the best ofc)

# page optimizations
Ship the catalog as a built file	about 85 ms on every page load; pages with all solves shipped skip the 705 KB engine download	+48 KB gzip; catalog and WASM must be versioned together
Ship the precompute's plans to the page	first Mornye solve in WASM 181 ms to 75 ms	+2.2 kB gzip; touches precompute, web/kept/ and the page
Insights page sends the picks it already has	369 ms to 78 ms on the slowest team	a few lines; the page is currently disabled
Strip symbols, start with 32 MB of memory	download −5.2%, about 10 ms cold on traces	browser profiles lose function names
Warm-up in a second worker	next small request about 55 ms to 10–20 ms	needs checking in real browsers; do last

# before final push
review all resonator's rotation
goatcounter
update push setting in github
also have a compute time + stats page gear/teams/etc browser compute speed
move iris moe and wuwalab references to a credits/about page after removing all custom frames

# summon input
more realistic summon echoes

# themes
light mode or other themes/custom

