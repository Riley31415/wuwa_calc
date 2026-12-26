use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

const NAMED: &str = "solve";

// What earlier runs worked out, a file for each team, named by all it comes from: `reach.rs`.
pub struct Kept(PathBuf);

impl Kept {
    pub fn new(folder: PathBuf) -> Kept {
        fs::create_dir_all(&folder).expect("a folder to keep solves in");
        Kept(folder)
    }
    fn place(&self, key: &str) -> PathBuf {
        self.0.join(key).with_extension(NAMED)
    }
    pub fn of(&self, key: &str) -> Option<String> {
        fs::read_to_string(self.place(key)).ok()
    }
    pub fn keep(&self, key: &str, solve: &str) {
        let half = self.place(key).with_extension("half");
        fs::write(&half, solve).expect("a solve to keep");
        fs::rename(&half, self.place(key)).expect("a solve to keep");
    }
    pub fn forget_all_but(&self, keys: &HashSet<String>) {
        for file in fs::read_dir(&self.0).expect("the kept solves").flatten().map(|f| f.path()) {
            let is_solve = file.extension().is_some_and(|end| end == NAMED);
            if is_solve && !file.file_stem().and_then(|key| key.to_str()).is_some_and(|key| keys.contains(key)) {
                fs::remove_file(file).expect("a solve to forget");
            }
        }
    }
}
