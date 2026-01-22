use crate::core::game::*;
use eframe::egui;
use egui::{Align, Color32, FontId, RichText};

const GREEN: Color32 = Color32::from_rgb(83, 141, 78);
const YELLOW: Color32 = Color32::from_rgb(181, 159, 59);
const GRAY: Color32 = Color32::from_rgb(58, 58, 60);

pub struct WordleApp {
    pub game: Game,
    pub input: String,
}

impl WordleApp {
    pub fn new(game: Game) -> Self {
        Self {
            game,
            input: String::new(),
        }
    }
}

impl eframe::App for WordleApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("Wordle");
                ui.add_space(16.0);

                draw_board(ui, &self.game);
                ui.add_space(16.0);

                draw_input(ui, self);
            });
        });
    }
}

fn draw_board(ui: &mut egui::Ui, game: &Game) {
    let cell_size = egui::vec2(40.0, 40.0);

    for row in 0..MAX_TURNS {
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::left_to_right(Align::Center), |ui| {
                for col in 0..WORD_LEN {
                    let (ch, color) = if let Some(guess) = game.guesses.get(row) {
                        let c = guess.word.chars().nth(col).unwrap();
                        let color = cell_color(guess.result[col]);
                        (c.to_ascii_uppercase(), color)
                    } else {
                        (' ', Color32::DARK_GRAY)
                    };

                    let text = RichText::new(ch.to_string())
                        .font(FontId::proportional(24.0))
                        .color(Color32::WHITE);

                    ui.add_sized(cell_size, egui::Button::new(text).fill(color));
                }
            });
        });
        ui.add_space(4.0);
    }
}

fn cell_color(cell: Cell) -> Color32 {
    match cell {
        Cell::Green => GREEN,
        Cell::Yellow => YELLOW,
        Cell::Gray => GRAY,
    }
}

fn draw_input(ui: &mut egui::Ui, app: &mut WordleApp) {
    if app.game.finished {
        if app.game.won {
            ui.label("You win!");
        } else {
            ui.label("Game over");
        }
        return;
    }

    ui.horizontal(|ui| {
        let response = ui.text_edit_singleline(&mut app.input);

        if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            submit(app);
        }

        if ui.button("Enter").clicked() {
            submit(app);
        }
    });
}

fn submit(app: &mut WordleApp) {
    let guess = app.input.trim().to_lowercase();

    if guess.len() == WORD_LEN {
        let _ = app.game.submit_guess(&guess);
        app.input.clear()
    }
}
