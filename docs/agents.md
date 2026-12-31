# agents
What an agent on a kit, a check or the engine reaches for, so that a brief points here instead of saying it again. The
rules are `CLAUDE.md`'s. A script's commands are at its top, and `--help` prints them.

# looking the game up
- the look-up tools are the data export's, a repo of its own, in its `calc_export/`: the folder `DATA_EXPORT` names, else the
  one this repo sits in. there they are run as `python -X utf8 -I calc_export/look.py ...`, and find this repo by themselves inside
  that one or beside it (`WUWA_CALC` names another copy). without the data export there is only what is in `data/` and the docs
- `calc_export/look.py <resonator> <what> ...` first. it answers: a buff, passive, skill, bullet or damage row; the
  kit's text; who gives, takes or asks for an id or a tag; a skill's plays; a tag's id and names; an ability's or a
  blueprint's bytecode; a montage's notifies; a class of the client's C#. every line names the row, asset or offset it
  is from: cite that
- and of the calculator's side: `inputs` (each button's branches in `data/inputs/`), `play` (a skill's plays in
  `data/actions/`; two side by side), `kit` (the kit's presses by input and priority, and what each asks). a
  kit's static, const or function is read with `look.py <slug> kit <name>`, not with a regex of one's own
- several look-ups go in one call with a `,` between them: `look.py anna kit BA1 , play 1213001 , inputs "Basic press"`
- its answers are capped. narrow them in the tool (`--grep`, `--drop`, `--max`, `--width`, `--short`), not with a pipe,
  and ask for less (fewer ids, a regex, one function) before lifting the cap with `--all`
- a whole kit to write: `calc_export/engine/fullkit.py <build> <slug>` (its `docs/calc/actions.md` # A new kit)
- what a buff row asks for, and each row left out of `data/buffs/` with why:
  `calc_export/calcdata/bin/calcdata.exe buffs <slug> --show`. an echo, a sonata or a weapon: `calc_export/look.py - gear <name>` for its rows,
  `calc_export/calcdata/bin/calcdata.exe gear --show <name>` for what is made of them (its `docs/calc/gear.md`)
- a kit's frames against the game's: `calc_export/engine/check.py <build> <resonator>` (its `docs/calc/actions.md` #
  Checking against the calculator); its inputs and conditions: `calc_export/engine/inputcheck.py <resonator>` (`docs/calc/inputs.md`)
- a kit against the presses the data makes for it, and what moving it onto them needs: `python tools/generated.py list <id>`, this repo's own;
  its sequences and inherents, `pieces list <id>` of it; two
  answers of the `kits` command field by field: its `compare`
- where none of these answers: the data export's own docs and readers (its README has the index), then a script in the
  agent's scratch folder that gets them through its `calc_export/wuwa_calc.py`, as the tools of `calc_export/engine/` do. a
  lookup worth a second use becomes a command of `look.py`, not a script left in scratch
- the data export is a repo with rules of its own (its `CLAUDE.md`): the game's files are read-only, a pak is opened only
  through its `provider`, nothing is staged. never grep or walk its whole tree, as `export/out/` and `client/` take
  minutes: `git grep` there, or open the one file
- the calculator is built from the live client: `--build beta` only where live lacks the data

# reading the docs
- the README's index says which doc an area needs: read that one, and the section named, not all of `docs/`
- `docs/kits.md` and `docs/resonators.md` are 40k characters each, and `docs/kits.md` is rows by resonator: grep the
  resonator's name for what is by hand, departs or is open, and read the section it is in
- a finished kit of the same kind beside the one being written says more than the docs do: `docs/resonators.md` names
  which

# measuring a change
- `python tools/solves.py base` before a change, `diff` after it: every team solved by both at s0r1 and s6r5, each with
  everybody's Matrix and without, and compared. how many solves moved and by how much, in which teams, by resonator,
  whose picks changed, what failed, and both CPU times.
  `teams <name> ...` gives the numbers of the teams those resonators are in, to pick one for `trace` or `casts`.
  `base --head` takes the last commit as the before, where the change is already made
- `base --states all` solves all 18 states: for a change that only a cost with a main DPS reaches (a sequence or a
  refinement one member alone has, how a cost is shared out), or s0r0 (the standard weapons). `--states <name>,...`
  takes some. the `diff` after it solves the same ones
- `diff --features <rule>` builds the after with a rule of the game that is off: what it is worth (`docs/engine/rules.md` #
  switching one). `--no-default-features` builds it without what is on
- `trace <team> [state]` plays that team's best build in both, and prints the rows around the first that differs. `casts
  <team> [name] [state]` has both sides' casts of it beside each other
- `keep`, or `diff --keep`, makes the tree just measured the before of the next change: `base` is only for the first.
  `diff --to <file>` saves what it says
- a measure (`base`, `diff`, a build, the tests) is run under the budget (# scratch and load), in the foreground with a
  long timeout. a job that outlasts the tool's limit runs in the background, writes a last line of its own when it ends
  (`echo DONE $?`), and is waited on by a loop that ends at that line, alone in its message: never a fixed `sleep`,
  which waits on after the job is done, and holds back the answers of the calls sent with it
- a side is about 90 s of CPU, with `--states all` about 215 s. `clean` when done: the copy, its build and both sets of
  answers are outside the repo, and are scratch
- one fight: `cargo run --profile quick -- trace builds.txt` (`docs/engine/overview.md` # commands)
- a claim about speed is measured as `docs/engine/speed.md` says, not by `diff`'s two CPU times alone

# scratch and load
- one agent works in the tree. several at once each work in a copy of the repo and hand back a patch
  (`git diff` of the copy) and a report, which whoever coordinates applies. `solves.py` works on the repo it is in, so
  a copy measures itself
- the owner works on this machine: every heavy command (a build, the tests, a precompute, a long script) goes through
  `python tools/quiet.py -- <command ...>`, which holds it and all it starts to a few processors at the lowest CPU and
  disk priority, whatever `-j` or thread count it picks. `solves.py` does so by itself. no wrapper of one's own, no
  `start /low`, no `-j` alone: those cap one of the three, or not what the command starts
- the budget is `QUIET_CPUS`, set once by whoever coordinates. it counts logical processors, two to a real core: of the
  16 there are 8 cores, so "15 of 16" is the whole machine. every quiet job gets the same ones: several at once slow
  each other, not the owner, and none ends sooner for it
- one heavy job at a time for each agent, and no cold rebuild for a measure that a warm one answers: one target folder,
  kept until the task is done
- what is deleted and when is `CLAUDE.md`'s # orchestrators and fable and # Project Specific

# a brief
a brief has what only its writer knows:
- the goal, what is already ruled out, and the files it is about
- what to hand back: the patch, what was confirmed in the game with the class or asset named, what `diff` said, what
  is still open
- the two things `CLAUDE.md` wants said in each: that an agent cleans up its own scratch, and the data export's rule for
  the game's files
- this doc, for the rest

# what it cost before
fifteen agents that checked kits against the game were read back (December 2026), which is where the tools above come
from:
- 1,580 tool calls and 12.7M characters of answers; 729 of the calls and 5.2M of the characters were lookups in
  the data export
- each rebuilt the same dozen lookups, about 40 one-off scripts in all, and several printed 50 to 90k characters at
  once, which then had to be read back from a file
- docs read whole were 9% of what they read, kit files 14%, their own scripts' output 10%, decompiled C# 8%
- measuring what a change moved was put together by hand each time: a copy, two builds, two precomputes, a comparison
- eight of the questions they answered with scripts are now one `look.py` call each: 215 to 3,700 characters, 0.3 to
  1.7 s. a role's assets are exported the first time one is asked for (about 20 s), into the data export's
  `export/out/<build>/look/`: 838 MB for the live build with every resonator's
