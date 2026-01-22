use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub fn load_words<P: AsRef<Path>>(path: Path) -> io::Result<Vec<String>> {
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let mut words = Vec::new();
    for line in reader.lines() {
        let w = line?.trim().to_string();
        if w.len() == 5 && w.chars().all(|c| c.is_ascii_lowercase()) {
            words.push(w);
        }
    }

    Ok(words)
}
