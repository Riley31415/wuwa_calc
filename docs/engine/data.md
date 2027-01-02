# data
What the engine takes from `data/`, the game's data as the data export writes it (its `calc_export/calcdata/`): never
edited by hand. Two ways in:

| from | read by | when |
| --- | --- | --- |
| `actions/<resonator id>.json`, `buffs/<resonator id>.json`, `passives/<resonator id>.json`, `bullets/<resonator id>.json` | `build.rs`, into Rust tables: `M1310` (its plays) and `K1310` (its skills), `B1310`, `P1310`, `F1310` | at compile time |
| `rows` and `passives` of each entry in `gear/echoes.json`, `gear/sonatas.json`, `gear/weapons.json` | `build.rs`, into the same tables by the entry's id: `B8`, `B6000052`, `B21010016`, `P30` | at compile time |
| the rows of `buffs/` with a status's handler (`effect`), those they name and those that change a status's period | `build.rs` (`statuses`), into `STATUSES`, and what each hands its handler into `HANDED` | at compile time |
| `rows` of each token in `gear/tokens.json` | `build.rs`, into a table by the token's id: `T9`. `gear/matrix.json`, which cycle offers which, is read by nothing | at compile time |
| `resonators.json`, `gear/echoes.json`, `gear/sonatas.json`, `gear/weapons.json` | `src/gear.rs`, embedded in the program as they are | a file whole, the first time any of it is used |
| `levels.json` | `build.rs`, into what `src/engine/levels.rs` has: # levels | at compile time |
| `actions/`, `inputs/`, `names/`, `tags/`, `buffs/` of a resonator, and its Forte caps | `build.rs` (`build/presses.rs`), into the presses of a kit with `presses!`: # presses | at compile time |

- a kit names a table's row with `play(M1310, "...")` and `B1310.buff(...)`. both are looked up while compiling, so a
  row that isn't there fails the build
- `build.rs` also writes the text of `build.rs`, `Cargo.toml`, `Cargo.lock`, `src/` and `data/` into the program
  (`SOURCES`), and the compiler's version (`TOOLCHAIN`): the precompute tells from them what a team's solves come from
  (`docs/engine/precompute.md` # kept solves). the WASM has none of it
- `build.rs` reads the kits as well: `resonator!` has an arm for each kit that uses it, of what the kit declares
  (`docs/resonators.md` # kits), and `LISTED` has the same names for `Reach`
- a new field in a row of `actions/`, `buffs/` or `bullets/` is written out in `play`, `skill`, `buff` or `bullet` of `build.rs`, and added to
  `Play` (`engine/frames.rs`), `Skill` (`src/cooldowns.rs`), `Row` (`src/buffs.rs`) or `Flight` (`src/bullets.rs`). a field that
  `build/fields.rs` does not list stops the build: it is listed there as read, or as known and left out. so that file says which fields the build
  reads. what is left out makes no difference to it: a montage with nothing but such a field is still an empty one
- of `nodes/<resonator id>.json`, what each sequence, inherent and talent gives (`docs/extract/gear.md` # the parts of a resonator), the talents are read by
  nothing yet. what a play gives and launches is read for the kit's states (# presses) and for what a sequence or an inherent needs of it (# pieces)
- what a skill gives by a montage behind its first is not there at the cast: `build.rs` dates it at that montage's start
- what a row's frames mean is `docs/resonators.md` # frames, and how a press is made of its row and its kit
  `docs/engine/fight.md`
- reading the JSON at build time in place of the first use would save about 1 ms, 4 in a new page: not worth it

# resonators
- `data/resonators.json` has, by its id, what every resonator of the game is, its kit written or not: element, weapon
  type, max Energy, Forte caps, base stats and talents. a kit writes none of them: `r.element()`, `r.weapon()`,
  `r.max_energy()`, `r.max_forte()`, `r.stats()` and `r.talents()` read them (`src/gear.rs`). what a loadout
  has past them goes on its gear (the Waybreaker's mechsuit level is its weapon)
- a Forte cap there is 0 where no play fills or spends the gauge. a kit that counts a gauge in units of its own, or
  leaves one out, gives its three caps as `max_forte: Some(..)`
- a play's hits bring their element, damage type, subtype and scaling, one each. a cast gives none: a hit the kit writes
  by hand (`At::Frame`) needs them on its bullet or on its action. an action's also stand over its
  plays', and a bullet's over its action's. a hit that deals damage and lacks one stops the program with the action's
  name
- a play that deals another type in some state has its own key: name that one, not a `kind` (Camellya's Pruning)

# levels
`data/levels.json` has what goes by level alone: what every resonator has of its own (`INNATE`), the base of a Negative Status
and how an enemy's DEF grows. `src/engine/levels.rs` takes them at the two levels of a fight, and it is the one place for what the
game does not settle:

- `ENEMY` is our choice of enemy: its level, its base DEF and its RES. the game has DEF and RES by each enemy. this base DEF is
  the most common, and this RES is common among bosses, to all but their own element
- `OWN_DEF` is a formula of the client's code (`Calculation.CalculateHurt`), in no table
- `TUNE`, the base of a Tune Break, is by hand: no source of it is found. it is not in `Calculation`, nor a row of the tables of
  attributes and of a status's base. a search of the config tables for its number is not whole (`docs/pending.md` # exporter gaps)
- `MAX_OFFTUNE` (`mechanics.rs`) is by hand too. a parameter of the game's, `WeaknessDamageBaseValue`, has the same number,
  but its name speaks of damage and nothing in the client reads it, and no enemy's own row has a maximum as high

the site has them from the catalog (`fight`), so none is written twice.

# presses
`presses!(<id>)` in a kit file (`docs/resonators.md` # presses made from the data) brings in `OUT_DIR/presses/<id>.rs`, which `build.rs` writes:
`build/kit.rs` reads what the kit declares and joins, `build/presses.rs` makes a press of each skill its input lists give.
- each list is resolved as the game walks it, top down and first match wins, for every moment a press can come in: with
  nothing playing, and in the window of each other skill, on the ground and in the air. a press found with nothing playing has no
  `after`; one found only behind some skills has those. its `input_priority` is its height among the others of its input
- a press is whole when each condition has a word here: the ground, the window, a bar, how long the button was down, or a state or
  so many stacks of one joined to one of the kit's effects. a whole one is a `static`. one that is not, or that the kit builds on, is a `const`, `presses::<handle>`
- one press is one static. the generated text names every press as `&super::<handle>`, which is the kit's own static
  where it declares one (it hides the glob import) and the generated one where it does not. so an `after` or a `form_of` always
  names the press that is played
- a press that comes in more ways than one is several, one for each: the first has the handle, the others are forms of it named for what
  sets them apart (`FOEBREAKER_MID_AIR`, `FERAL_FANG_HOLD`). a montage that a state picks (`when` in `actions/`) is such a way too.
  the first of a skill's on a button names the others in `ways`, and a rotation that names it casts the one the button would give there
  (`docs/engine/transitions.md` # inputs and paces). a way takes the rest of its press from the first, but for its own end and plays.
  where the kit adds to such a montage itself it takes nothing: the kit writes all of it, and its place in the `ways` of its press
- so is a montage the skill's own ability picks (`picks` in `actions/`), where a plain one begins at the same frame: it stands in that one's place with what
  it goes on to, and what its pick asks is what the way asks. asked at the cast, as a fight has no word for a pick made later in the press: one that asks for
  what only comes on the way is not made. one without a hit where nothing plain begins any more only runs on, and is none either: the rotation cuts it.
  nor is one that differs in nothing but its looks
- where a pick goes on from a montage of the press, its gains come on the frame it begins (`Play::comes`)
- one that waits for the ground while a play of the press runs (`ground`) is part of that press: `Play::on_landing` goes over to it on the frame she
  lands, in the frames the tag it asks for is there. an ability that waits for that tag first and then for the ground is the same with one frame more to
  it: landed before the tag, she goes over as the tag comes. one that gives what the play before it doesn't, that hits or that goes on to more is not made
- one that a button goes over to (`down` of a pick, `goes_over`) is a press behind the plain one, begun by it: `LetGo` from the frame the montage it is
  asked in begins, or `At` the end of one where it is asked whether the button is still down. it has the gains of its hits and none at the cast, which
  were the plain one's, and is made where the plain one hits, as the fight puts a press in by itself behind one that does not
- a press that another begins has the montages its ability picks as ways too, by the ground or a state. what begins at a moment of its own,
  and not by what it meets, is one the next press comes after like any other (Verina's tap after her Heavy)
- a picked montage that only goes on past the skill's end is a way too, and gives what the skill's start gives no second time. the plain
  montage of a skill with one for both stands is the one played in the air (Lucy's Liberation)
- any other pick at a frame where no plain one begins (`picked_apart`) is a press of its own and no way of the plain: a
  `const` under the handle of its montage, else the plain one's with `_PICKED`, that plays the plain montages up to that frame and then the
  picked one. its comment says what goes over to it: the kit says which input that is, and its `hold` (0 where the press itself is the tap's)
- what is not made says so, `// not picked, <montage>: <why>`. a kit that builds on a press and leaves such a way out writes its own `ways`
- a pick that has the skill's own name, where the plain one's montage has another, takes that name, and the plain one its montage's
- where two sequences each pick a montage, the later one's comes first: who has it has the other too
- an Intro's montages of a state are ways of it as well: a visit that opens on the Intro opens on them
- a skill an input list gives that becomes no press is a comment in the generated file, `// left out, <skill>: <why>`: what the moment nearest to
  giving it still misses
- a skill with a play and no name in the data goes by `SKILL_<id>`, and its name is the kit's to say
- what neither a button nor the frames of another press begins (an event, a passive, a hand that waits on one) and that hits is made too
  (`triggered`), as a `const` whose comment says what begins it: who casts it, and when, is the kit's
- a tag that only plays put on is gone where none of those plays came before the press, so a kit needs no `own` join for it. asked only
  where a press itself needs the tag; a press that is refused by it keeps the plain answer
- an exact count (`==`, `!=`) is read as its two bounds, against the most the kit's effect, or the row it is built on, can stack to: a
  bound past it says nothing, and one past it that a press needs is the kit's to say. where every branch of a skill asks one count,
  what comes behind that skill finds that count
- a held button is asked at every length a branch tells apart, from its `holdAfter` on. what a shorter hold or a tap gives there needs
  no longer one, so each press has the shortest `hold` that gives it, and the one that asks least has the plain handle
- a hold's own skill that deals nothing, and whose tag the release asks for, is the charge: no press, but the start of the play of what
  its release gives, up to the first frame that lets it out
- a condition that the others of the list already settle is left out: what a press lies above in `input_priority` is not asked again. a tag
  is taken as held behind a play that gives it for as long as the next press can come (`plays`, `added`, `skills` in `tags/`), and a
  counted chain (`plusCount`) as at the stage the play before it leaves
- a skill with several montages is several things to come after: a tag is judged by the montage that was played, where the next press
  comes on, and an `after` names the kit's press that has that montage. a kit's press stands for the data's by its montage too
- a new hold behind a held skill is a new hold, and only its release lets go of the old one. each blueprint has its own `holdAfter`
  and `holdRepeats`, and what frame they come to is `docs/engine/transitions.md` # how long a hold is
- a skill joined to another (`skill(1402402): skill(1402401)`) has no press of its own, and each branch of it is a way to the other's, asked with its own tags.
  one with no montage that only hands on (Ciaccona's 1407100) comes to what its `hands` say, join or not
- what gives no press (a command, a skill the kit says is `never`) still bars what the game asks after it: that is asked not to be met
- two presses are held against each other only by what both ask in the same moment, so an order that differs from one moment to the next
  parts a press by what it comes after, and only a real circle is the kit's to settle
- an Intro is made where the game casts it (`castBy`): one that nothing of hers casts is no press (another mode's), and where she has several each
  asks what its trigger does. where the data has no trigger for any of hers, which of several comes is the kit's to say
- where she stands is asked on each frame the next press can come on, from the window's opening to the skill's end: an Intro that lands
  in between gives both the ground's presses and the air's
- a Tune Break is in an `after` where its row has a window: the others open theirs as they end, and a chain is over by then
- `in_window` is on a press the game refuses, behind some skill, before the window that our priorities would let it out ahead of
- `air`, `lands`, `rise`, `fall`, `bound`, `touches` and `groundsArriver` go on the play as the data has them, and the fight asks them at the frame of the cut
  ([transitions.md](transitions.md) # where a press leaves them). an `end_position` in the kit goes over them
- a gain between hits is a bullet of the press, and a dated `all` takes the gauge's most. a loss that goes on behind the skill's end is
  the tick of a state the kit has. so is a hit of a state the play itself gives, where the kit ticks that state: the press has it no more
- a gain the data gives by a row goes with what that row asks: the gifts of the press have the gain under the row's `needs`, and where it stands
  in place of the play's own amount, `Gifts.instead` leaves that one out. what `ends` a row is asked not to hold, as the game refuses a row
  that would end at once (**C#** `BaseBuffComponent`, `CheckRemove` and `RemoveTagExistAll`). a row with a `period` is no gain, and one that asks
  a sequence or an inherent the play's own amounts leave out is the kit's to say
- a skill a summoned body begins as she begins hers (**C#** `SkillBehaviorAction.UseSummonSkill`: a play with an `actor`, whose skill and montage
  name she has too) is played beside hers in the same press, `.apart()`, from where its own start lies behind hers. it is the play of the state the
  press is in, else the plain one, and only where its hits are not hers. one her play `casts` on another body is beside it the same way, from the cast's frame
- a skill with no montage that a button casts to hand on to another (`hands` at its start; [actions.md](../extract/actions.md)) is the first play of the press
  it leads to, which has its button, cast, priority, cooldown and gains, and the other's cast as its `subcast`: `<the other's handle>_BY_<button>`, a form of
  the other's press, one for each it hands on to. one that adds none of these is passed over, and its button gives the other's own press
- a skill that goes on running and waits for a button (`hands` on `["ability ends"]` or to a summoned body's skill, with a `button` in `on`) makes a press of that
  button for what it begins: what stands while the skill runs is asked as a state, each skill whose play holds a tag it asks for is an `after` of its own, and what it refuses
  is judged once the play before has let go of its tags
- a bar that picks between plays and that their own hits change is asked as each bullet is let go (**C#** `SkillBehaviorAction`, by the montage's
  `SkillBehavior` notify), not at the cast: the play without `when` gets the other's hits by `.or_hits` ([fight.md](fight.md) # a press's hits that a bar picks),
  and no press of its own begins with the other. two that differ in more than their hits are not paired, and such a press is the kit's to say
- the generator knows no resonator. what one kit needs otherwise is a join or a field in that kit
- a tag that starts or ends while the window is open is judged as it opens
- what an Outro's state leaves that only a sequence or an inherent has (its row `needs` the node) is that piece's to give, on the Outro and to who
  comes in (`is_left_by_outro`; Lynae's S2)
- an Outro is made with the pieces, as it is made of buff rows (`Maker::outro` in `build/pieces.rs`): a row its node names ends as the next Intro's
  tag lands, and what it runs out into is what the Outro does. a row that is given goes to who comes in (`qte`), or to all where it is a `team`
  row (`qte_team`). a bullet it shoots is a press of its own, `<handle>_HITS`, played at `HANDOFF`. a kit that adds to either builds on
  `presses::<handle>`, and its own `<handle>_HITS` is the one that is played. a kit that writes an Outro of its own under another name gets none
- what a row takes from who comes in is told, as no change can say it, and so is a montage of hers that a state picks
- a press gives the states its plays give (`Maker::gifts` in `build/pieces.rs`): for each effect of the kit, by its `rows`, on the play's own
  frame or with the hit that brings it, under what the row asks for where that has a word. a tag that the play's own skill holds all along asks
  nothing. the kit writes no such give of its own. one under a condition is made where it is asked at its own moment: at the cast, with a hit or as the
  press ends (`gives.on` with `ability ends`). on a later frame it is asked on that frame (`Change.then`), as
  a gain, a take and a turn there are. a row given on a frame that is nothing but what it gives (Aemeath's 1210072014) is that give, under what it asks
  (`gifts_through`). a gain under a condition
  (`gainsIf`) is such a change too, so it is in `gifts` and not in the `gives` of its hit, and what the press itself answers by then is not asked.
  it asks what the play gives it under too
- so is a gain that a play gives by `gives.at` as it asks for something, where the play does not have it on that frame already (`terms_of` in
  `build/terms.rs`). a bar it sets, or moves by another's amount, is a
  `BarMove` of that change. by the amount of a bar the kit does not have, it is told. one into a bar that holds nothing is left out, and a kit
  that counts something of its own in a bar the game uses for another thing renames the game's to `Kind::None` (Carlotta's Forte3)
- what a row does to a bar as it runs out (`runsOut`) is the kit's to write. a play that gives such a row, where no effect of the kit names it, is told (`left_by` in
  `build/terms.rs`): `<row> as it runs out: ...`
- gives of one frame stand in the order `gives.at` has them, as changes are made one after another: what asks for a count of a state is asked ahead
  of what raises it (Luuk's third mid-air Basic)
- a span (`gives.held`, `Maker::spans_of`) gives its state at its first frame and takes it at its last, or as the press is cut. where its row leaves
  another row of the state behind (`runsOut`, `cutShort`), the state is given again there, so that its clock starts as the span ends (Augusta's windows)
- a row that only raises a bar gives the state that the kit counts that bar by: one whose rows the game gives by what the bar holds (Denia's Dark
  Core, 1211300011)
- what the kit asks of a bar that its press spends by the data goes in the press's `effect`, asked ahead of the gifts of the same frame. a
  bullet of the kit's on that frame comes after them (Zhezhi's imprints)
- it stays the kit's, and the generated file says why above the presses, where the kit gives the state otherwise than on a press (a hook, an
  effect: `by hand`) and not by rows of its own, which the play's give stands beside,
  where a press the kit has gives it and its plays do not (`not on every press`, `not given by its plays`), and where a
  press of the kit gives that state itself or by a press it queues (`<handle> gives by hand what its plays do`)
- those gives stand in a field of their own (`Action.gifts`), so a kit's press built on `presses::<handle>` keeps them beside whatever
  `effect` and `bullets` it writes, its own changes first (`Press::new` joins them). one that writes `gifts` replaces them
- a press lays the Negative Statuses and the Shiftings its plays lay (`STATUSES`, `build/lays.rs`), in the same field: with the hit that gives the row
  to its target, or a row that does nothing but lead to it, and where a bullet with no hit of its own gives it, on the frame it is launched
  (a cut before that frame loses it: one that another bullet launches past the cut is the kit's to write, `docs/pending.md` # Exporter gaps)
- so does what is worn from birth and answers a hit of hers (`born.rows`, and `born.branches` under the mode, which the kit names by one of the
  branch's rows): on each hit that it asks for by skill or damage row, in the hit itself, as the passive's action runs in the call that sets it off
  (`CharacterPassiveSkillComponent`). its cooldown is a state of the press file's own, `PRESS_<id>_COOLDOWN`
- a status stays the kit's where the kit lays it on that press itself (`gives by hand what its plays do`) and where it names the worn row. it is told,
  `<status> not laid …`, where what it asks has no word here, where only some of a press's forms lay it, for a bullet that lasts or lands behind the
  press, and for a worn row that answers a hit which lays the status itself: an older way to lay the same. no status is made on a side
- a montage that is a way of its press gives and takes for itself: where that differs from what its press does, it has `gifts` of its own in place of
  that one's. one that gives nothing where its press gives is told, as no gifts is its press's. the frames of a play that counts from its own first are
  moved by where it comes in the press
- a press takes the states its plays end the same way and in the same field (`build/takes.rs`, from the play's `ends` and what it removes itself): all of a
  state, or as many as the row that takes it says, before what is given at that moment, off the team where the kit has the team hold it. a row that ends it is asked
  its own `needs` too, and a tag that the taken row gives itself asks nothing. one that gives as many as it takes (`asMany`) is the same change's `.each()`, of the
  enemy's statuses too, and that there is some of it to take asks nothing. one that leaves what it counts (`keeps`) is a gift with `Change.keeps`. behind a take of all of it there is no other, but of the enemy's statuses, which others lay meanwhile: every hit takes those.
  the gifts are made from the file `pieces!` names, so a second Rover body that has the presses needs its own id there.
  what a node's row ends, or one in a piece that takes the state, is that piece's to say,
  but for a row the kit has as a state of its own, or one that is
  the same take as another but for an ask turned round: those two are one
- a take stays the kit's, and the file says why, where another effect or hook of the kit takes the state or the press itself does; where the forms of a
  press or the rows of the effect differ in when it goes (`not in all its forms`, `its rows go at different times`); where only one row goes (`<row> stays`)
  or all of them only sleep (`<row> sleeps`) and the kit's state has no `sleeps`; where the play gives it too and the kit does that by hand;
  where it goes with a tag another may have; and where the `when` has no word here. so a row that only removes another does not belong in an effect's `rows`.
  a row that is there only through another of them (its tick's give, what its `stacksOf` counts, a bullet it clears) or while a play runs goes along and stays for nothing
- a row's need of a tag of a sequence is asked as the kit's piece of it, and a tag that only rows of `nobody` give is never there
- what an Outro's wait on who comes in brings (a row that ends by the tag of taking over, `is_handed_over`) is not ended by its own resonator's Intro, though `ends`
  lists it there: the wait is on the next, and nobody hands over to themselves
- what a bullet takes off the target as it lands with a hit of the press is that hit's (`At::Hit`), so it goes behind the kit's own hooks of the hit. a tag that several
  buffs give, none of which the kit has as a state, is asked as the kit joined the tag of that name in `presses!`
- a take of an enemy's Negative Status is a consumption, which others answer (`Fight::consume`), but one that turns it into something else is not: the game names
  nobody for that (`ConvertBuffToAnother` removes without an instigator, `EmitBuffStackInstigatorChanged` fires only with one)
- a loss the kit says by `lost_at_cast`, `lost_with_it` or a duration is not counted as a take by hand, and leaves the press's own to the data
- a take at a frame is lost where the press is cut before it, so one on the play's last frame goes with the press's end, and a give there comes with it. one by a bullet that lands behind the press's end (Cartethyia's Crown) is the kit's to keep
- a bullet that is fired beside the presses and deals nothing itself is a press too, a side (`build/sides.rs`, from `playedBy`):
  `presses::BULLET_<id>` has every hit the clock leads to from its launch, `BULLET_<id>_<hit>` one that is asked for by itself, and
  `DESTROYED_<id>` what a bullet fires as a play destroys it with its children: all of them by the clock, due or not. a kit's press
  built on a side adds its name, node and effect, and needs no time
- the press whose play launches a side fires the kit's press of it (`Maker::fires`, in `Action.gifts`) on the launch's frame, under what
  is asked on the way. a destroyed bullet has to stand for an effect of the kit (`rows: rows(&[bullet(<id>)])`), which is asked for and
  taken. where it can't be said the generated file has `not fired`, with why
- no side has what a bullet fires as it ends or hits (`atEnd`, `onHit`): how long it flies is not in the data
- a play under a tag of hers has the hits of it already: join the tag in `presses!`, and fire no side beside it
- the dodges and the jump are made apart, by `engine/build/dodges.rs` (`docs/engine/transitions.md` # priority)
- not made: Tune Breaks, and a field's hits that hang on more than the clock
- weighed and not taken: a table of what kits add, joined to the presses as the program starts (a press in two places, and work at
  every start); a second file beside each kit for the generator (hooks are Rust, so half of a press would stay in the kit)

# button tables
`build/tables.rs` makes `Resonator::buttons` (`src/engine/buttons.rs`) from `data/inputs/` and `data/tags/`: for each
event of a button its branches in the game's order, each a row of bits it needs and bits it needs off. every kit's
presses come from them (`src/engine/picks.rs`, `docs/resonators.md` # picking by the tables)
- a bit is the stand, the window, the skill's end, how long the button was down, or a tag, a count, a bar, a stage. a
  resonator's fit one `Word`, and the build stops where they do not
- who puts a bit up: a play over its frames (`Buttons::plays`), or a `Giver`: an effect of the kit, a bar, a stage, a
  cooldown's tag, the player, nobody (`Unknown`), or the buffs behind the tag (`Kept`, made by `build/holders.rs`)
- a `Kept` has the buffs that give a tag, those they come from or are cleared by, and those their conditions name, each with
  its time, its most and what it gives as it ends, and the frames of the plays that give and take them. `Standing` runs
  it over the presses since she came in. where one of them is given or taken in a way it has no word for (an event, a passive, a
  branch of the skills, `unread`), an `Unknown` stands beside it
- tags whose buffs hang together share one `Kept`, and the giver says which of its buffs count for the tag. so what stands behind them is
  worked out once for all, and a buff that clears another's does it for each tag. those with nothing in common stay apart: a button that
  asks for one does not work out the others
- a tag with `fight` in the data is no bit: it is answered as the table is made, and so it is for the presses
- a tag goes to an effect as it does for the presses: by its `rows`, or by the join in `presses!`. a join that says
  `never` is passed over where a play of the data gives the tag: the kit writes such a press by hand
- `OUT_DIR/buttons/<id>.txt` lists what each resonator's tables ask that nothing answers, with the branches
- a skill no branch gives has no row: it is cast by the ability of the skill in front, as a charge let go is, or by a
  summon
- a cooldown is no part of the pick: the button gives its press, which is then refused. where a branch itself asks for the tag of its press's
  cooldown and the button gives nothing else, the press counts as given too (`waits_alone`), so that a watch waits it out as any other
- what stands behind a tag runs out on the game's clock, as an effect does, and a play's frames go by the real one: a buff of 2 s outlasts a
  Tune Break put in. that break is a press among them: it says where she stands behind it, and ends what it cuts
- a held button gives twice: as it goes down and once it was down long enough. what it gives as it goes down counts against the hold
  only where that skill is a charge with nothing of its own (`Buttons::charges`)
- where a table does not answer, the press's own fields do (`given()` returns `None`): a press no branch names, the first of a
  fight, one asked for a moment to come, a branch that gives nothing (`refusing-branches`, `docs/engine/rules.md`), and a hold whose button gives a press of its own as it goes down
- a branch that hangs on a condition or tag nobody answers is no refusal: a fight that reaches it stops with the press and what it hangs on
- the walk is kept through one frame's asks (`Walks`), and a watch's answer until something it looked at changes
  (`docs/engine/transitions.md`). what a table reads of the fight notes itself as any read does. what turns by time alone, a stretch, a stage, a
  kept tag, notes its frame in `LeftBehind::turns_at` as it is asked: a new kind of such a bit has to as well, or the answer goes stale
- a kept tag's frame is that on which another number of it can stand, not the next on which one of its buffs is renewed: what a play gives as it
  ends is worked out as if it ended on the frame asked, so it comes by any later frame the same (`Standing::plays_on`)
- what does not hang on the fight is worked out once a press: what a play has up by its frames (`Stretch`), and what each button comes down
  to there (`Rest`), the rows that can still fit with only the bits left to ask. a new kind of giver goes in `is_up`, and in `turns_in`
  where time alone turns it

# pieces
`pieces!(<id>)` in a kit file (`docs/resonators.md` # sequences and inherents made from the data) brings in `OUT_DIR/pieces/<id>.rs`, which
`build/pieces.rs` makes of `nodes/`, `buffs/`, `passives/`, `actions/`, `tags/` and `inputs/`:
- a piece is the rows its node names, the rates of its sequence (`"S3"`), and the rows that work, or that a play gives, only with one of its
  own (`works` or `needs`, `node`). such a row is said where the resonator is born with it, where a skill gives it as it starts, or where every skill
  it pays on holds it from its first frame to its last, which is as good as always. one given at a later frame has no word
- a row's stats are its pay, `when` a `Trigger` and `on` the side it is asked on: `cast` is `at_cast`, `hit` `after_hit`, `end` `at_end`.
  a hit that puts up a status does it `at_hit`: what goes by a status inflicted asks as the hit lands, and sees none put up after it. a
  `cooldown` is a buff of its own that the change gives and asks not to be held. what it gives is the kit's effect of that row, else one
  made here, `S6_<row>`. rows given together that differ in what they pay alone are one buff (`buffs!`), and two that the kit has as one
  effect are given once
- a row of a node that another of its rows gives for a time (Jiyan's second inherent) is not worn: the game puts it on as she is made, so it
  is over before a fight
- a row with another `with` it has that one too. of the rows only an inherent's text ties to it (`byText`), one that pays what the rows the tables name
  pay already is no part of it: nothing says she is given both (Cartethyia's second inherent)
- a bullet of a row of the node's that a play shoots with the node alone (`bullets.with`, `launches`) is played on its frame by the presses that are the play
  without it (Verina's S6, in the air)
- of a row that some presses give for the node alone, the piece has those: a press that gives it to anyone has it as its own gift (Flux Moonbow, beside
  what Iuno's S6 adds)
- an effect of the kit that takes its `rows` from `..pieces::<piece>` stands for those rows as one that names them does
- `when` by a skill is the kit's presses of that skill
- and asked of a hit, the side presses that no other skill's press fires, as a bullet's hit is its skill's (Buling's S1)
- a tag that only skills have, in `works` or `needs`, is the presses of those skills
- life `of its most`, hers or a target's, is full in a fight: `>` is always so and `<` never, unless the kit joins it (`[hp, of its most, <=, 0.6]: always`, Danjin's S5). a Forte
  bar's share is asked of the bar
- a row given while a bar stands somewhere (`whileThere`), or for as long as a play runs (`gives.while`, or `held` over all its hits), is no buff: the piece pays
  what it pays, where the bar stands there or on that press
- a row set off by the tag of being in a fight is `at_start`
- a shield the team puts up (`on` `shield`) is `at_every_hit`, asked by `Applied` on `SHIELD`
- a hit that only heals has no press: what plays it gives `HEALS`
- a row that is only given with one of its own (`needs`), and that an effect of the kit names, is the kit's to give: said by both it would be
  given twice. a piece names in `rows` what it is made of and wears, never a buff it gives, or the presses would take that as always held
- a state asked for that has no word counts as one she is not in: what wants it does nothing, what wants it gone is as if it did not ask
- `when` by damage rows is `Trigger::Deals`, and by one that only runs others (`damage` in `actions/`), those it runs.
  by bullet it is that of the rows they deal in the presses where only they do. a press where another bullet
  deals the same row beside them has no word: the engine's hit knows its row and not its bullet
- what a passive does asks that the buff which teaches it works, where the node does not settle it. a teammate's cast or hit (`by`) is `at_every_cast` or `at_every_hit`, a `tick` is `Fire::Change`
- what the last fight's end sets off (`fight ends`) is `at_start`, less what has run out or ends in combat. rows that tick only out of combat
  are told: what they leave goes by what she did before
- what its own node answers of `works`, `needs` and `ends` is settled, and so is the fight being on. what a buff's `sleeps` says (`.works`) is left to it
- a sequence's rate for a skill is asked with the piece's own state where that skill's montage has other rates under the state's tag (Roccia's S4). the
  same rates with and without the tag (Hiyuki's S2) are raised either way. where the montage already has the sequence's rate, `pieces!`
  has none to say, be it by the text or by a row only a note ties to the node (Zani's S5)
- `when` by a damage type the engine has no word for is told, never taken as any type
- told apart: a row nothing in the data gives (`has no giver in the data`), a node nothing answers to, and a piece whose rows are all read and do
  nothing a fight counts, which is whole (`pieces count` has these on a line of their own)
- what has no word here is told (`unsaid`), and such a piece is a const for the kit to finish. a piece with nothing to do is whole only where
  a press or a montage asks for it, as they carry it then. a row that does nothing and that nothing goes by is left out (told where
  it has a tag of its own, which something the data lacks may read), and so is what
  she takes and withstands (`HERS_TO_TAKE`)
- every row of a node, and what it does and gives down to the last, is written, told, or named above the piece with the reason (`// left out: ...`).
  `dropped` reads them from the data and not from what the generator went through, so a path that forgets one shows: it is told, the piece is not
  whole, and `tests/rows.rs` fails
- a skill a condition names that no press here has is named the same way. where the kit writes that skill's play, but by a word the build can't read
  (a function, a table), it is told instead: the press is there, and the piece would leave it out (Augusta's Sublime is the Sun)
- the generator knows no resonator: it reads the kit's name, presses, joins and `rows` (`build/kit.rs`)

# names
`data/names/<resonator id>.json` (`docs/extract/names.md`) is read by `build.rs` into each row of `M<id>`: `Play.name` is a
`Title` (`engine/title.rs`: a move, a stage, a note), of the play's own key where it has a row, else of its skill. `Action::name()` is
what the action writes over the name of its last play that is not `.apart()`; `Press` has it with the prefix. No name is read in a fight.

# buffs
`data/buffs/<resonator id>.json` has the numbers of a resonator's buffs, by the game's row, which
the data export writes (`docs/extract/gear.md` # Resonators: what each number is read from, and what is left
out). what gives a buff, when it works and what ends it early are the kit's:
```rust
static S1_CRIT: Effect = Effect { name: "Sanhua S1: Solitude's Embrace", ..B1102.buff(1102901002) };
static ZHEZHI_OUTRO: Effect = Effect { name: "Zhezhi: Outro", ..buffs!(B1105, 2002202111, 2002202112) };
static S5: Effect = Effect { name: "Sanhua S5: Unraveling Fate", when: BURSTS, ..B1102.buff(1102905001).worn() };
```
- `B1102` is a resonator's table, `data/buffs/1102.json`: a row is not always in the table its number starts with
  (an Outro's is 2002...)
- `.buff(id)` is the whole of it: its stat, paid for each stack, its time, its stacks and how they run out, whether a
  swap ends it, and what it needs to work (`works` and `waking`: `docs/engine/fight.md` # asleep). a field the kit
  writes stands over the row's. a state that pays nothing is a row too, with no stats: what it is for is the kit's to
  write over it
- an `amps` line is a stat as well, `Amp<key>`, and one that crits is a `CritRate` and a `CritDmg` (`amplified` in `build.rs`): `.line()` and
  `.stats()` read them. a `subtype` its row asks for is the line's tag. a key the engine has no stat for leaves the row without any
- the build warns of a buff a kit has in a sequence that no node of the data lists or leads to (`strays` in `build/pieces.rs`): either the kit is
  wrong, or the data does not know whose the row is
- a row with no `stats` in the file pays by something else it has there (`converts`, `levels`, ...), which the engine
  doesn't read but for `raises` (`.raises(id)`), or was not read (`unread`): its times are read as any row's, and `.buff`, `.line` and `buffs!` fail the build
- `.strain(id)` is a row's Tune Strain payout as a `Convert`, `.strain_more(id, more)` the same with the stacks that another row counts more, and
  `.status_now(id, stacks)` the percent that a status deals at once by a row (`docs/extract/gear.md` # what a row does)
- `buffs!` is several rows that come and go together, as one. the build fails where their times, stacks or swaps
  differ. each must pay one stat: a row with none fails the build there, as in `line`
- `.worn()` makes it a piece, for a row that is there for good
- `.line(id)` is a row's stat alone, for a `Pay`, or beside a stat the import lacks. a row of several stats fails the
  build there. `.line(id).1` is its number, where the kit gives it a tag of its own (one the import has no word for, so
  left off the row) or takes one row's from another's
- `.lasts(id)` is how long a row lasts and how that time runs (`keepsTime`, `pauses`: `docs/engine/fight.md` # timers), and nothing else, for
  an effect that writes the rest itself: `duration: B1105.lasts(1105040011)`. a row that is there for good fails the build there. `.time(id)` is the same as
  a `Time`, and
  `.lasts_in_turn(&[ids])` the time of rows that follow one another
- `.sleeps(id)` is what a row needs to work and nothing else, and `.works(id)` the same as a `Trigger`. of a row's
  `works`, `build.rs` takes the lists it can tie: the field, a row, and a tag that rows of the same table give and nothing else
  does. a tag a skill, a play or a sequence gives, or a row of someone else's, is left out, and is the kit's to write. a
  row with nothing tied fails the build in both
- a row that is asked after is told by the effect that names it in its `rows`: one no kit names is left out too
- what an effect names is its `rows`, which no fight reads: `tests/rows.rs` checks them in the source, and a traced
  fight says them for the page (`docs/engine/pages.md` # the report of a fight). a stat the import has is read from it
  with one of these three, in the effect or in a const or function of its file the effect names: from the row, or from
  another of its rows that pays the very same (two forms of one state). a row that pays none may be named alone
- rows that are the steps of one sum (5% for each 10, one row a step) are named by their first and last, which the
  kit's `Convert` reads
- every row in `rows` says its kind (`engine/effect.rs`): `buff(1105001028)`, `passive(..)`, `skill(..)`, `bullet(..)`,
  `tag(..)`, since one number can be a buff and a passive both. a table reads a buff by its bare number.
  `sequence(5)` is what a sequence multiplies its moves' rates by, `sequence_skill(3, 12101201)`
  and `sequence_bullet(5, 120999004)` where a skill or a bullet has its own: the import's `"S5"`, `"S3 12101201"` and
  `"S5 bullet 120999004"`. `"S4 damage 1110901001"`, of what a buff deals, is `sequence_skill(4, 1110901001)`. the engine adds every `MulMv` a hit has (`engine/stats.rs`), so it stands as it is only on
  a move no other `MulMv` is on
- before using a row, read what it asks for: the data export's `calc_export/calcdata/bin/calcdata.exe buffs <slug> --show`

# bullets
`data/bullets/<resonator id>.json` has the times of the bullets that are no hit of a play: a field, a summon, a
sword left on the ground (`docs/extract/actions.md` # Bullets). each reader fails the build where the row has no such time:

| what | reader (`src/bullets.rs`) | from |
| --- | --- | --- |
| how long it lives, as an effect's time | `duration: F1102.lasts(1102030001)` | `seconds` |
| the same as a number, for a sum | `F1209.frames(120900508)` | `seconds` |
| until it can hit | `F1403.delay(1403004003)` | `delay` |
| between its hits on one target | `F1209.interval(120900503)` | `interval` |
| from its launch to that of the first it fires of another, on the game's frame: a tick after the row's time, or its own life where that comes at its end. with the hitlag that holds it where its attacker's time is its own: a launcher that its plays hold each another way fails the build | `F1301.after(1301600005, 1301600007)` | `after`, `atEnd`, and `hitlag` of `playedBy` in `actions/` |
| between two of those | `F1203.every(1203601005, 1203601006)` | `every` |

- `interval` and `every` refuse a time that is no whole number of frames
- what launches it, on which frame, is in `playedBy` of the hits it leads to: a side has it (# presses)
- `tests/rows.rs` refuses a life or an interval written by hand by an effect that names the `bullet(..)`

# periods and cooldowns
each reader gives a `Time` (`docs/engine/fight.md` # timers), or the `Duration` an effect takes. only the next stage's are
frames. each fails the build where the row has no such time:

| what | reader | from |
| --- | --- | --- |
| a buff's ticks | `..B1505.ticks(1505009005)` in place of `..TICK`: its period, and whether the first comes at once | `period`, `ticksAtOnce` |
| its period alone, for an `Every::By`, or a kit whose first tick is its own | `B1410.period(1410010103)` | `period` |
| the gap between two answers of a trigger | `duration: B1403.cooldown(1403907001)` | `cooldown`, or `cooldownPerTarget` |
| the same of a passive | `duration: P1307.cooldown(1307073)`; `P1211.cooldown_of(rows)` for rows that all have one | `passives/` |
| the cooldown presses share, with its charges | `static BECKON_CD: Cooldown = K1211.cooldown(1211045)` | `cooldownSeconds`, `charges` |
| what a Sequence makes of it, where the game has another skill then | `upgrade: K1403.upgrade(&S1, 1403015)` | the same, of that skill |
| when a skill's next stage opens, and how long it stays open | `K1301.opens(1301610)`, `K1301.stays_open(1301610)` | `nextWindow` |

- a press has its own skill's cooldown from its play: it writes none. its charges it does write (`charges`). a later
  stage of a skill has 0, which is none
- a cooldown the game keeps as a buff is no cooldown of the press but a state of that row, which the press `lacks` and gives as
  it is cast: `duration: B1410.lasts(1410100014)`, or `B1304.cooldown(1304310001)` for the gap of a trigger. why:
  `docs/engine/fight.md` # what makes a press valid
- a kit counts a cooldown once, whether the game has one for each target or attacker: the same against one enemy
- a period that is no whole number of frames is one like any other: a tick keeps the rest for the next
  (`ActiveBuffInternal.PeriodCallback`). of the rows the kits read only Lingyang's Concerto has one (0.14 s, 8.4 frames)
- `cooldownDelay` is not read: no kit has a skill with one
- `tests/rows.rs` refuses each of these times, and a duration, written by hand where a row the effect names has the very
  same, and a press's or a shared cooldown the skill it plays has. a time that differs from its rows stays by hand, with
  a row in `docs/kits.md`

# seconds
`src/gear/seconds.rs` reads every time the data has in seconds, for `build.rs` and `src/gear.rs` both: `units`, as a
`Time` counts it, for a buff, a passive, a skill and an echo, and whole frames of it (`frames` in `build.rs`) for a bullet (`docs/engine/fight.md` # timers
has the split):
- a time acts on the first tick at or past it (`TimerSystemInstance.Tick`): 0.034 s on frame 3, 0.1 s on 6. no time
  stays 0
- one that is no whole number of units is rounded up to one. a single row is: 1307100012's 24.700001 s
- one under 20 ms acts on the next tick, so it is 1 frame: a buff's timer is then `Next` in place of `Delay`
  (`ActiveBuffInternal.ResetDurationTimer`, and `ResetPeriodTimer` for its period)
- a skill's cooldown is a `Delay` of 20 ms at least (`GroupSkillCdInfo.StartSkillCdTimer`), so one under 20 ms would be
  2 frames, not 1. none is: every echo's is 8, 12, 15, 20 or 25 s

# gear
`data/gear/` holds every 3- and 4-cost echo, every sonata, every weapon of 4 stars or more and the tokens of the Matrix, which
the data export writes from the game's rows (`docs/extract/gear.md`: what an entry has).
`src/gear.rs` embeds the files, and makes what a name stands for the first time it is used, then keeps it. An entry is
kept by the game's id, an echo's its monster's, and has its English `name`.

A name in `src/echoes/` or `src/weapons/` is one line, with that id:
```rust
HERON_MAINSLOT [HERON] = echo_with(6000052, heron);        // its casts in brackets, in order
MOONLIT_CLOUDS = sonata(8, MOONLIT_CLOUDS_FIVE);
VERDANT_SUMMIT = weapon(Rarity::Limited, 21010016, VERDANT_SUMMIT_GEAR); // its tier is not in the game's data
```

- an entry has only what always holds: its stats, an echo's cost and casts, a sonata's echoes, a weapon's type. a list
  of five numbers is one a refinement. every buff is written in Rust
- `sonata` takes what its last piece does as `Effect`, `weapon` what it does at each of its five refinements (`ranks!`).
  the entry's name and stats are added to it
- `echo` is for one that only deals damage. an entry with `"buffs": true` does more, and using it through `echo` panics
  with its name: `echo_with` takes a function that edits the mainslot and its casts. it also corrects any other echo
- **a buff names its row and reads its time from it, as a kit's does** (# buffs, # periods and cooldowns). the table is
  the entry's: `rows: rows(&[buff(110004211)]), duration: B21010016.lasts(110004211)`. its rows have times and no stats,
  so `.buff`, `.line` and `buffs!` stop the build. only an echo's row that is `by` the text, and what it gives, are whole. `docs/echoes.md` # rows has how to find the row
- a weapon's row goes by the id it has at the first refinement, which is how the file writes it: an effect is written
  once for the five (`ranks!`), and none of its times differs by refinement
- how much longer a row makes another: `f.extend(&SNOWFALL_CRIT, const { B30.extends(31000030013) })`
- `tests/rows.rs` refuses a time a piece's effect writes by hand where a row it names has it, and one of an effect that
  names no row. a time the import lacks stays by hand, with its row named and a line in `docs/kits.md` # echoes and
  sonatas or # weapons
- a team is solved again where an entry a piece's tables are of changes: `Reach` knows `B8` and `P8` as names of
  sonata 8's entry
- `readies_outro!` writes the edit of an echo that only readies a buff for the next Outro, `gives_at` has a cast give
  its buffs that many frames in, whether it hits or not
- `gaze!`, `CONCERTO_ON_SKILL` and `after_tune_break!` (a buff for each wearer as anybody's Tune Break ends) are effects
  several weapons share (`weapons/shared.rs`)
- a weapon only had at one refinement is another name: `MARCATO_R5 = only(&MARCATO[4])`
- names are declared in `loaded!` and `echoes!`: the precompute reads each entry of those by itself, and any other macro
  counts for every team (`DECLARING` in `src/site/reach.rs`)
- `tests/gear.rs` makes every entry of the three files, used by a kit or not
