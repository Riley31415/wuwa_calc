use serde_json::Value;

use super::pairs;

// The fields a row of the data may have: those read here, and those left out on purpose. Any other stops the build.
pub struct Fields {
    read: &'static [&'static str],
    left: &'static [&'static str],
}

pub const PLAY: Fields = Fields {
    read: &[
        "actor",
        "air",
        "animPriority",
        "blocks",
        "bound",
        "breakPoint",
        "cast",
        "castBy",
        "castPriority",
        "casts",
        "chainFrame",
        "charges",
        "clearsBreak",
        "cooldownGroup",
        "cooldownSeconds",
        "effects",
        "endSkill",
        "fall",
        "fieldFrames",
        "gainsIf",
        "groundsArriver",
        "hands",
        "hits",
        "input",
        "lands",
        "motionStop",
        "nextSkill",
        "nextWindow",
        "onCast",
        "otherwise",
        "picks",
        "qteFrames",
        "rise",
        "stamina",
        "staminaRate",
        "starts",
        "then",
        "timestop",
        "touches",
        "when",
    ],
    left: &[
        "chainEnd",
        "clearsInputs",
        "cooldownDelay",
        "ends",
        "gives",
        "launches",
        "montageEnd",
        "playedBy",
        "programs",
        "sent",
        "touched",
    ],
};
// One cast of an echo, and what of it goes otherwise pressed in the air. `src/gear.rs` reads it as it runs.
pub const ECHO_CAST: Fields = Fields {
    read: &[
        "air", "arrival", "bullets", "charges", "cooldown", "element", "end", "kind", "morph", "scaling", "type",
        "window",
    ],
    left: &["bound", "fall", "inAir", "lands", "rise", "touches"],
};
pub const HIT: Fields = Fields {
    read: &[
        "bullet",
        "commitFrame",
        "concerto",
        "damage",
        "element",
        "energy",
        "forte1",
        "forte2",
        "forte3",
        "forte4",
        "heal",
        "hitFrame",
        "launchFrame",
        "mv",
        "offtune",
        "scaling",
        "stamina",
        "subtype",
        "type",
    ],
    left: &["gives", "heals", "mvPer", "or"],
};
pub const BLOCKS: Fields = Fields { read: &["casts", "dodge", "echo", "input", "jump", "swap"], left: &[] };
pub const BUFF: Fields = Fields {
    read: &[
        "adds",
        "also",
        "amps",
        "clears",
        "cooldown",
        "cooldownPerAttacker",
        "cooldownPerTarget",
        "cutShort",
        "emptiedBySpill",
        "ends",
        "expiresBy",
        "extends",
        "extendsBuffs",
        "gains",
        "gives",
        "lostOnSwap",
        "needs",
        "nothing",
        "on",
        "once",
        "overflows",
        "passives",
        "period",
        "plays",
        "raises",
        "raisesStacks",
        "refuses",
        "runsOut",
        "seconds",
        "stacks",
        "starts",
        "stats",
        "statusNow",
        "staminaRate",
        "strain",
        "strainMore",
        "takes",
        "team",
        "ticksAtOnce",
        "to",
        "unnamed",
        "waking",
        "when",
        "whileThere",
        "works",
    ],
    left: &[
        "about",
        "asMany",
        "atLeast",
        "attributes",
        "binds",
        "bindsTeam",
        "by",
        "byStack",
        "chance",
        "clearsBullets",
        "converts",
        "cools",
        "cuts",
        "effect",
        "extendsTimes",
        "given",
        "high",
        "ids",
        "ifHeld",
        "keeps",
        "keepsBeat",
        "keepsTime",
        "leavesWithGiver",
        "levels",
        "low",
        "marks",
        "note",
        "one",
        "passes",
        "pauses",
        "recharges",
        "server",
        "sets",
        "shield",
        "spends",
        "squad",
        "stacksOf",
        "summon",
        "summoner",
        "takesAllBut",
        "ticks",
        "triggerChance",
        "unread",
        "upTo",
        "whose",
        "with",
        "within",
    ],
};
pub const PASSIVE: Fields = Fields {
    read: &[
        "cooldown",
        "cooldownPerAttacker",
        "cooldownPerTarget",
        "gives",
        "nothing",
        "on",
        "takes",
        "to",
        "unnamed",
        "when",
    ],
    left: &[
        "about",
        "by",
        "calls",
        "casts",
        "clearsBullets",
        "does",
        "effect",
        "given",
        "giver",
        "groups",
        "ids",
        "ifNew",
        "mostPerEcho",
        "plays",
        "runBy",
        "server",
        "signals",
        "unread",
    ],
};
pub const WORKS: Fields = Fields { read: &["all", "any", "none", "notAll", "of"], left: &[] };
pub const ASKED: Fields = Fields {
    read: &["abilities", "blueprints", "buffs", "cooldowns", "elsewhere", "node", "plays", "skills"],
    left: &["code", "tag"],
};
pub const BULLET: Fields =
    Fields { read: &["delay", "fires", "gives", "interval", "seconds"], left: &["hits", "turns"] };
pub const FIRED: Fields = Fields { read: &["after", "atEnd", "bullet", "every", "hitlag"], left: &["times"] };
pub const WAY: Fields =
    Fields { read: &["command", "nextStageOf", "plusCount", "skill", "upTo", "when"], left: &["event", "unread"] };
pub const TAG: Fields = Fields {
    read: &[
        "abilities",
        "acts",
        "added",
        "blueprints",
        "born",
        "buffs",
        "code",
        "cooldowns",
        "fight",
        "nobody",
        "parts",
        "player",
        "plays",
        "rows",
        "skills",
    ],
    left: &["elsewhere", "name", "onOthers"],
};
pub const NAME: Fields = Fields { read: &["group", "handle", "note", "stage", "talent"], left: &[] };
// A resonator's parts, and what each has.
pub const NODES: Fields = Fields {
    read: &["S1", "S2", "S3", "S4", "S5", "S6", "I1", "I2"],
    left: &["name", "normal", "skill", "liberation", "intro", "forte", "outro", "tuneBreak", "matrix", "born"],
};
pub const NODE: Fields =
    Fields { read: &["byText", "name", "noted", "rows"], left: &["acts", "branches", "bullets", "by", "unread"] };
// A token of the Matrix, and one of its cycles.
pub const TOKEN: Fields = Fields {
    read: &["rows"],
    left: &["by", "cycles", "enemies", "gives", "name", "passives", "support", "text", "unread"],
};
pub const CYCLE: Fields =
    Fields { read: &[], left: &["from", "name", "roles", "season", "seasonName", "support", "tokens", "until"] };

impl Fields {
    pub fn reads(&self, field: &str) -> bool {
        self.read.contains(&field)
    }
    pub fn check(&self, at: &str, row: &Value) {
        for (field, _) in pairs(row) {
            let is_known = self.read.contains(&field.as_str()) || self.left.contains(&field.as_str());
            assert!(is_known, "{at} has `{field}`: read it, or name it as left out in build/fields.rs");
        }
    }
}
