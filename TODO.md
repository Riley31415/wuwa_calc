

#
create a "team building" filter system
make sure it still has search bars and keyboard shortcuts to access
fix compare weapon in multiple slots table too large
remove pins

# tier list
nav bar
improve ui for gear change in loadout view

# matrix
much better ui
invidual invest in matrix value
add best weapons as a list
add best sequences as a list

# tb stuff
tb preference as a timing cancel marker
team level and section level
find tb timeout frames (cant tb after lib/intro etc)

# cleaning
do a large scale cleanup of helper methods and things in the engine
reorganize the file structure to reduce the number of circular import workarounds
move helpers to be in seperate files from the actual engine
move src/tuning and explorer to a tools/ in the main project directory
set a maximum line length of 120 characters for code files (.ts)
max file length: 1000 lines
remove all of the huge comments at the top of resonator files. only add the explanatory comments above the relevant buffs or actions
try to clean up extraneous or oneoff/workaround fields added to various classes/interfaces
make sure all team results are identical after cleaning

after cleaning, work on optimization of the engine, especially all of the new transition and input system and auto cancel system.
lets also try to optimize the precompute proccess, serving, and size of data.
keep investigating optimizations in different parts of the website and engine. do not ask questions as the user is not present,
just keep working and report possibilites you are unsure about at the end.

# to get from wuwalab
all swap ins
new frames
hitlag
transform echo noinput duration - assumed full animation rn
lingyang cancels research

# missing resources
fully implement current HP, healing
implement vibration bar
implement stamina, 
midair jump restriction

# seq support rotations
seq support rotations based on er

# rankings
rank teams by mdps sig gain
rank teams by best subdps sig gain
rank by best high invest substats gain

# crit fish
crit fish distribution (optimize build for a level of fishing)
bar to choose number of runs attempted

# waiting for wuwalab
chixia
yuanwu
youhu
luumi
aalto
jianxin - via maygi
hrover - via maygi
yinlin - via maygi
jiyan - via maygi
xly - via maygi
calcharo - via iris