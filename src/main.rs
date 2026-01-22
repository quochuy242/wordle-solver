mod core;

use core::game::Game;
use core::wordlist::load_words;
use rand::seq::SliceRandom;

const DATA_PATH: &str = "data/answers.txt";

fn main() {
    let words = load_words(DATA_PATH).expect("Failed to load words");

    let secret = words.choose(&mut rand::thread_rng()).unwrap().clone();

    let mut game = Game::new(secret);

    // CAUTION: Hard core to test
    let _ = game.submit_guess("crane");
    let _ = game.submit_guess("apple");

    println!("{:#?}", game);
}
