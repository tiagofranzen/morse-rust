//! Everything on screen. The background is pure black, so an OLED can switch off whatever is idle.

use crate::App;
use crate::morse::{ROOT, TREE};
use crate::symbol;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, Align2, Color32, FontId, Frame, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, vec2};

const FAINT: Color32 = Color32::from_gray(45);
const DIM: Color32 = Color32::from_gray(80);
const GRAY: Color32 = Color32::from_gray(140);
const WHITE: Color32 = Color32::from_gray(210);
const BLUE: Color32 = Color32::from_rgb(50, 140, 255); // dots
const ORANGE: Color32 = Color32::from_rgb(255, 140, 20); // dashes
const GOLD: Color32 = Color32::from_rgb(120, 95, 35); // digits
const GOLD_TEXT: Color32 = Color32::from_rgb(235, 195, 80);

const COL: f32 = 1.4; // the tree's columns are this much further apart than its rows

/// A painter that works in tree units: columns and rows, scaled to fit the window.
struct Canvas {
    p: Painter,
    rect: Rect,
    s: f32,
}

impl Canvas {
    fn new(p: Painter, rect: Rect) -> Self {
        Self { p, rect, s: (rect.width() / 18.).min(rect.height() / 10.9) }
    }

    /// The pixel position of a column and row of the tree, which is centered in the window.
    fn at(&self, col: f32, row: f32) -> Pos2 {
        Pos2::new(self.rect.center().x + (col - ROOT.0) * COL * self.s, self.rect.top() + (row + 2.75) * self.s)
    }

    fn text(&self, at: Pos2, anchor: Align2, text: impl ToString, size: f32, color: Color32) {
        self.p.text(at, anchor, text, FontId::proportional(self.s * size), color);
    }
}

impl App {
    pub fn draw(&self, ui: &mut egui::Ui) {
        let time = ui.input(|i| i.time);
        egui::CentralPanel::default().frame(Frame::new().fill(Color32::BLACK)).show(ui, |ui| {
            let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::hover());
            let c = Canvas::new(painter, response.rect);
            self.header(&c, time);
            self.tree(&c);
            self.flash(&c);
            legend(&c);
        });
    }

    /// The end of the text, and a blinking underline where the next letter lands.
    fn header(&self, c: &Canvas, time: f64) {
        let skip = self.text.chars().count().saturating_sub(20);
        let cursor = if time % 1. < 0.5 { '_' } else { ' ' };
        // The letter being played takes the color of the node that is beeping.
        let beeping =
            self.at.filter(|&(_, on)| on).map(|(i, _)| (i, if self.code.ends_with('-') { ORANGE } else { BLUE }));
        let mut job = LayoutJob::default();
        for (i, ch) in self.text.chars().enumerate().skip(skip).chain([(usize::MAX, cursor)]) {
            let color = beeping.filter(|&(at, _)| at == i).map_or(WHITE, |(_, color)| color);
            job.append(&ch.to_string(), 0., TextFormat::simple(FontId::monospace(c.s * 0.6), color));
        }
        let galley = c.p.layout_job(job);
        let top_left = Pos2::new(c.rect.center().x, c.rect.top() + 0.6 * c.s) - galley.size() / 2.;
        c.p.galley(top_left, galley, WHITE);
        c.text(c.at(ROOT.0, -1.15), Align2::CENTER_CENTER, "MORSE CODE", 0.26, DIM);
    }

    fn tree(&self, c: &Canvas) {
        // While the key is held, light the node the release would land on.
        let lit = Lit(self.code.clone() + self.down.map_or("", |t| symbol(t.elapsed())));

        // Lines first, so they never draw over a node.
        for n in TREE {
            let (pc, pr) = n.parent();
            c.p.line_segment([c.at(pc, pr), c.at(n.col, n.row)], lit.stroke(n.code));
        }
        for n in TREE {
            let at = c.at(n.col, n.row);
            let stroke = lit.stroke(n.code);
            let fill = if lit.on(n.code) { stroke.color } else { Color32::BLACK };

            // Dashes are bars, dots are circles, the letter sits inside.
            if n.code.ends_with('-') {
                c.p.rect(Rect::from_center_size(at, vec2(1.1, 0.54) * c.s), 8., fill, stroke, StrokeKind::Inside);
            } else {
                c.p.circle(at, 0.27 * c.s, fill, stroke);
            }
            c.text(at, Align2::CENTER_CENTER, n.letter, 0.32, lit.ink(n.code));
            if self.show_codes {
                code_bars(c, n.code, at);
            }
        }
    }

    /// The letter just keyed, big, fading out.
    fn flash(&self, c: &Canvas) {
        if let Some((letter, t)) = self.flash {
            let fade = (1. - t.elapsed().as_secs_f32() / 0.6).max(0.);
            c.text(c.at(1., 6.2), Align2::CENTER_CENTER, letter, 1.6, WHITE.gamma_multiply(fade));
        }
    }
}

fn legend(c: &Canvas) {
    let lines = [
        ("dot: tap space bar", BLUE),
        ("dash: hold space bar", ORANGE),
        ("enter: play, esc: stop", GRAY),
        ("tab: show the codes", GRAY),
    ];
    for (i, (text, color)) in lines.into_iter().enumerate() {
        c.text(c.at(9.5, 5.6 + 0.45 * i as f32), Align2::LEFT_CENTER, text, 0.22, color);
    }
}

/// A node's code under it, as small dots and bars.
fn code_bars(c: &Canvas, code: &str, at: Pos2) {
    let mut x = at.x + 0.1 * c.s;
    for ch in code.chars() {
        let w = if ch == '-' { 0.1 } else { 0.05 } * c.s;
        c.p.rect_filled(Rect::from_min_size(Pos2::new(x, at.y + 0.395 * c.s), vec2(w, 0.05 * c.s)), 0.025 * c.s, GRAY);
        x += w + 0.035 * c.s;
    }
}

/// The path lit in the tree.
struct Lit(String);

impl Lit {
    fn on(&self, code: &str) -> bool {
        self.0.starts_with(code)
    }

    /// Is a path being keyed? Then everything off it calms down.
    fn keying(&self) -> bool {
        !self.0.is_empty()
    }

    fn color(&self, code: &str) -> Color32 {
        if self.on(code) {
            if code.ends_with('-') { ORANGE } else { BLUE }
        } else if self.keying() {
            FAINT
        } else if is_digit(code) {
            GOLD
        } else {
            DIM
        }
    }

    fn ink(&self, code: &str) -> Color32 {
        if self.on(code) {
            Color32::BLACK
        } else if self.keying() {
            FAINT
        } else if is_digit(code) {
            GOLD_TEXT
        } else {
            WHITE
        }
    }

    fn stroke(&self, code: &str) -> Stroke {
        Stroke::new(if self.on(code) { 3. } else { 1.5 }, self.color(code))
    }
}

/// Digits are the five-symbol codes.
fn is_digit(code: &str) -> bool {
    code.len() == 5
}
