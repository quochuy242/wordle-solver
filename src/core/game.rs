pub const WORD_LEN: usize = 5;
pub const MAX_TURNS: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Green,
    Yellow,
    Gray,
}

#[derive(Debug)]
pub struct Guess {
    pub word: String,
    pub result: [Cell; WORD_LEN],
}

#[derive(Debug)]
pub struct Game {
    secret: String,
    pub guesses: Vec<Guess>,
    pub finished: bool,
    pub won: bool,
}

#[derive(Debug)]
pub enum GuessError {
    GameFinished,
    InvalidLength,
}

impl Game {
    pub fn new(secret: String) -> Self {
        Self {
            secret,
            guesses: Vec::new(),
            finished: false,
            won: false,
        }
    }

    pub fn can_guess(&self) -> bool {
        !self.finished && self.guesses.len() < MAX_TURNS
    }

    pub fn submit_guess(&mut self, word: &str) -> Result<(), GuessError> {
        if !self.can_guess() {
            return Err(GuessError::GameFinished);
        }

        if word.len() != WORD_LEN {
            return Err(GuessError::InvalidLength);
        }

        let result = evaluate(&self.secret, word);
        let guess = Guess {
            word: word.to_string(),
            result,
        };

        if result.iter().all(|c| *c == Cell::Green) {
            self.finished = true;
            self.won = true;
        } else if self.guesses.len() + 1 == MAX_TURNS {
            self.finished = true;
        }

        self.guesses.push(guess);
        Ok(())
    }
}

// Wordle evaluation logic function
pub fn evaluate(secret: &str, guess: &str) -> [Cell; WORD_LEN] {
    let mut result = [Cell::Gray; WORD_LEN];
    let mut used = [false; WORD_LEN];

    let g: Vec<char> = guess.chars().collect();
    let s: Vec<char> = secret.chars().collect();

    // Pass Green
    for i in 0..WORD_LEN {
        if g[i] == s[i] {
            result[i] = Cell::Green;
            used[i] = true;
        }
    }

    // Pass Yellow
    for i in 0..WORD_LEN {
        if result[i] == Cell::Green {
            continue;
        }

        for j in 0..WORD_LEN {
            if !used[j] && g[i] == s[i] {
                result[i] = Cell::Yellow;
                used[i] = true;
                break;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repeated_letters() {
        let secret = "apple";
        let guess = "allee";

        let result = evaluate(secret, guess);

        assert_eq!(
            result,
            [
                Cell::Green     // a
                Cell::Yellow    // l
                Cell::Gray      // l
                Cell::Gray      // l
                Cell::Yellow    // e
            ]
        );
    }
}
