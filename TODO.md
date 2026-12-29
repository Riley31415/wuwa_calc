

# fixing custom and gaps
fix all kits.md gaps
move iris moe and wuwalab references to a credits/about page

# llm
see "Phrololab LLM accessibility" old chat log
finish static pages
instead of damage optimizer, literally compute them all
test on free model agents
check if we can remove the gear optimizer part of the solver and literally just solve all combos now (and the shown one is the best ofc)

#
compile time, or one time, rotation cut per character for easy combining
character rotations do not depend on the other members of the team EXCEPT: energy generation, which must be solved by correct ER instead, and cooldown times which must be solved by inserting a wait for the prior character before swapping/outroing

better toolchain for exporting data to tables, or directly to rust?

loop 3/4 fast path


#
clean up action fields
clean up Effect fields
test if we can use the full damage formula/type fields rather than simplifying amp keys

# page optimizations
Ship the catalog as a built file	about 85 ms on every page load; pages with all solves shipped skip the 705 KB engine download	+48 KB gzip; catalog and WASM must be versioned together
Ship the precompute's plans to the page	first Mornye solve in WASM 181 ms to 75 ms	+2.2 kB gzip; touches precompute, web/kept/ and the page
Insights page sends the picks it already has	369 ms to 78 ms on the slowest team	a few lines; the page is currently disabled
Strip symbols, start with 32 MB of memory	download −5.2%, about 10 ms cold on traces	browser profiles lose function names
Warm-up in a second worker	next small request about 55 ms to 10–20 ms	needs checking in real browsers; do last

# before final push
goatcounter
update push setting in github
also have a compute time + stats page gear/teams/etc browser compute speed

# summon input
more realistic summon echoes

# themes
light mode or other themes/custom

# maybe api
add a stat/buff/kit/frame api
