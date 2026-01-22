mod core;
mod ui;

use core::game::Game;
use core::wordlist::load_words;
use rand::seq::SliceRandom;
use ui::app::WordleApp;

const DATA_PATH: &str = "data/answers.txt";

fn main() -> eframe::Result<()> {
    let words = load_words(DATA_PATH).expect("Failed to load words");

    let secret = words.choose(&mut rand::thread_rng()).unwrap().clone();

    let game = Game::new(secret);
    let app = WordleApp::new(game);

    let options = eframe::NativeOptions::default();
    eframe::run_native("Wordle Solver", options, Box::new(|_cc| Box::new(app)))
}
