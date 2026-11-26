use std::error::Error;
use std::fs;

const SAVE_FILE: &str = "best_score.txt";

pub fn load_best() -> Result<u32, Box<dyn Error>> {
    let text = fs::read_to_string(SAVE_FILE)?;
    let best = text.trim().parse()?;
    Ok(best)
}

pub fn save_best(score: u32) -> std::io::Result<()> {
    fs::write(SAVE_FILE, score.to_string())
}
