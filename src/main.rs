//! Learn Morse code with the space bar: tap for a dot, hold for a dash, and watch the tree
//! light up the path. Type a text and press Enter to see and hear it played.

mod audio;
mod morse;
mod view;

use eframe::egui::{self, Event, Key};
use morse::{code_of, find, score};
use std::time::{Duration, Instant};

const DASH: Duration = Duration::from_millis(200); // held this long or more: a dash (2 units)
const GAP: Duration = Duration::from_millis(300); // silence that ends a letter (3 units)
const WORD: Duration = Duration::from_millis(1500); // silence that ends a word, lazier than the standard 7 units
const TYPING: Duration = Duration::from_millis(1500); // after a typed letter, space is a space for this long

fn symbol(held: Duration) -> &'static str {
    if held >= DASH { "-" } else { "." }
}

struct App {
    code: String,                               // the path lit in the tree: the letter being keyed, or played
    text: String,                               // the letters keyed or typed so far
    down: Option<Instant>,                      // when the space bar went down
    last: Instant,                              // the last key event
    typed: Option<Instant>,                     // the last letter typed on the keyboard
    word_end: bool,                             // a letter was just keyed, so a word space may follow
    score: Vec<(Instant, bool, String, usize)>, // playback, see `morse::score`
    at: Option<(usize, bool)>,                  // playback: the letter being played, and whether its tone is on
    flash: Option<(&'static str, Instant)>,     // the last letter keyed, shown big for a moment
    show_codes: bool,                           // show the codes under the nodes
    beep: audio::Beeper,
}

impl App {
    fn new() -> Self {
        Self {
            code: String::new(),
            text: String::new(),
            down: None,
            last: Instant::now(),
            typed: None,
            word_end: false,
            score: Vec::new(),
            at: None,
            flash: None,
            show_codes: false,
            beep: audio::Beeper::new(),
        }
    }

    fn playing(&self) -> bool {
        !self.score.is_empty()
    }

    /// While typing, the space bar is a space instead of the key.
    fn typing(&self) -> bool {
        self.typed.is_some_and(|t| t.elapsed() < TYPING)
    }

    fn stop(&mut self) {
        self.score.clear();
        self.at = None;
        self.beep.set(false);
        self.code.clear();
    }

    fn keys(&mut self, ctx: &egui::Context) {
        for event in ctx.input(|i| i.events.clone()) {
            match event {
                Event::Key { key: Key::Escape, pressed: true, .. } => self.stop(),
                _ if self.playing() => {}
                Event::Text(typed) => self.type_text(&typed),
                Event::Key { key, pressed, repeat: false, .. } => self.key(key, pressed),
                _ => {}
            }
        }
    }

    /// Letters and digits typed on the keyboard. The space bar sends a space as text too; that is not typing.
    fn type_text(&mut self, typed: &str) {
        let letters: String = typed.chars().flat_map(char::to_uppercase).filter(|&c| code_of(c).is_some()).collect();
        if !letters.is_empty() {
            self.last = Instant::now();
            self.typed = Some(self.last);
            self.word_end = false;
            self.text += &letters;
        }
    }

    fn key(&mut self, key: Key, pressed: bool) {
        self.last = Instant::now();
        match (key, pressed) {
            (Key::Space, true) if self.typing() => {
                self.typed = Some(self.last);
                self.text.push(' ');
            }
            (Key::Space, true) => {
                self.beep.set(true);
                self.down = Some(self.last);
            }
            (Key::Space, false) => {
                self.beep.set(false);
                if let Some(t) = self.down.take() {
                    let next = self.code.clone() + symbol(t.elapsed());
                    if find(&next).is_some() {
                        self.code = next; // off the tree? ignore it
                    }
                }
            }
            (Key::Backspace, true) => {
                self.text.pop();
                self.word_end = false;
            }
            (Key::Tab, true) => self.show_codes = !self.show_codes,
            (Key::Enter, true) => {
                self.code.clear();
                self.score = score(&self.text, Instant::now());
            }
            _ => {}
        }
    }

    /// Follows the score: the tone and lit path of the step we are in, and a reset at its end.
    fn play(&mut self) {
        let now = Instant::now();
        match self.score.iter().find(|step| step.0 > now) {
            Some((_, on, lit, at)) => {
                self.beep.set(*on);
                self.code = lit.clone();
                self.at = Some((*at, *on));
            }
            None if self.playing() => self.stop(),
            None => {}
        }
    }

    /// Silence ends a letter, then a word.
    fn silence(&mut self) {
        let quiet = self.last.elapsed();
        if self.down.is_some() || self.playing() {
            return;
        }
        if quiet >= GAP && !self.code.is_empty() {
            let letter = find(&self.code).map_or("", |n| n.letter);
            self.text += letter;
            self.flash = Some((letter, Instant::now()));
            self.code.clear();
            self.word_end = true;
        } else if quiet >= WORD && self.word_end {
            self.text.push(' ');
            self.word_end = false;
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.ctx().request_repaint_after(Duration::from_millis(30));
        self.keys(ui.ctx());
        self.play();
        self.silence();
        self.draw(ui);
    }
}

fn main() -> eframe::Result {
    let window = egui::ViewportBuilder::default().with_inner_size([1100., 720.]).with_title("");
    let options = eframe::NativeOptions { viewport: window, ..Default::default() };
    eframe::run_native("morse-rust", options, Box::new(|_| Ok(Box::new(App::new()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_space_bar_is_not_typing() {
        let mut app = App::new();
        app.type_text(" "); // what the space bar sends along with its key press
        assert!(!app.typing());
        app.type_text("a");
        assert!(app.typing());
        assert_eq!(app.text, "A");
    }
}
