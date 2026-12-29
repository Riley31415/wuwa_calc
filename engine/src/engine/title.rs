use std::fmt;

// What a press is called: its move, which of the move's stages it is (0 where it has one), and what sets it apart from
// another press of the same name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Title {
    pub group: &'static str,
    pub stage: u32,
    pub note: &'static str,
}
pub const UNNAMED: Title = Title { group: "", stage: 0, note: "" };
pub const fn named(group: &'static str) -> Title {
    Title { group, ..UNNAMED }
}
// The game's name for it, with another note.
pub const fn noted(note: &'static str) -> Title {
    Title { note, ..UNNAMED }
}
impl Title {
    pub const fn stage(self, stage: u32) -> Title {
        Title { stage, ..self }
    }
    pub const fn note(self, note: &'static str) -> Title {
        Title { note, ..self }
    }
    pub fn or(self, data: Title) -> Title {
        match (self.group, self.note) {
            ("", "") => data,
            ("", note) => data.note(note),
            _ => self,
        }
    }
    // Several stages of one move, each note said once.
    pub fn joined(of: &[Title]) -> String {
        let stages: String = of.iter().map(|name| name.stage.to_string()).collect();
        let mut notes: Vec<&str> = Vec::new();
        for note in of.iter().flat_map(|name| name.note.split(", ")).filter(|note| !note.is_empty()) {
            if !notes.contains(&note) {
                notes.push(note);
            }
        }
        shown(of[0].group, &stages, &notes.join(", "))
    }
}
fn shown(group: &str, stages: &str, note: &str) -> String {
    let stages = if stages.is_empty() { String::new() } else { format!(" {stages}") };
    let note = if note.is_empty() { String::new() } else { format!(" ({note})") };
    format!("{group}{stages}{note}")
}
impl fmt::Display for Title {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        let stage = if self.stage == 0 { String::new() } else { self.stage.to_string() };
        to.write_str(&shown(self.group, &stage, self.note))
    }
}
