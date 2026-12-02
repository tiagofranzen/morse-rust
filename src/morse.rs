//! The Morse tree: which code is which character, where it sits on screen,
//! and how a text is played.

use std::time::{Duration, Instant};

/// One unit of Morse timing: a dot lasts 1, a dash 3, a letter gap 3 and a word gap 7.
/// 100 ms per unit is 12 words per minute.
pub const UNIT: Duration = Duration::from_millis(100);

/// The antenna, where the tree starts: dashes branch off to its left, dots to its right.
pub const ROOT: (f32, f32) = (5.5, 0.);

pub struct Node {
    pub letter: &'static str,
    pub code: &'static str,
    pub col: f32,
    pub row: f32,
}

impl Node {
    /// Where this node's line to its parent starts.
    pub fn parent(&self) -> (f32, f32) {
        find(&self.code[..self.code.len() - 1]).map_or(ROOT, |p| (p.col, p.row))
    }
}

const fn node(letter: &'static str, code: &'static str, col: f32, row: f32) -> Node {
    Node { letter, code, col, row }
}

/// Every character, its code and its place on the card. CH, Ö and Ü are real German
/// characters that happen to sit on the way to the digits.
#[rustfmt::skip]
pub static TREE: &[Node] = &[
    // dashes
    node("0", "-----", 0., 0.), node("CH", "----", 1., 0.), node("O", "---", 2., 0.), node("M", "--", 4., 0.), node("T", "-", 5., 0.),
    node("9", "----.", 1., 1.), node("Ö", "---.", 2., 1.), node("Q", "--.-", 3., 1.), node("G", "--.", 4., 1.),
    node("8", "---..", 2., 2.), node("Z", "--..", 4., 2.),
    node("7", "--...", 4., 3.),
    node("Y", "-.--", 2., 4.), node("K", "-.-", 3., 4.), node("N", "-.", 5., 4.),
    node("C", "-.-.", 3., 5.), node("X", "-..-", 4., 5.), node("D", "-..", 5., 5.),
    node("B", "-...", 5., 6.),
    node("6", "-....", 5., 7.),
    // dots
    node("E", ".", 6., 0.), node("I", "..", 7., 0.), node("S", "...", 9., 0.), node("H", "....", 10., 0.), node("5", ".....", 11., 0.),
    node("U", "..-", 7., 1.), node("F", "..-.", 8., 1.), node("4", "....-", 10., 1.),
    node("Ü", "..--", 7., 2.), node("V", "...-", 9., 2.),
    node("2", "..---", 7., 3.), node("3", "...--", 9., 3.),
    node("A", ".-", 6., 4.), node("R", ".-.", 7., 4.), node("L", ".-..", 8., 4.),
    node("W", ".--", 6., 5.), node("P", ".--.", 7., 5.),
    node("J", ".---", 6., 6.),
    node("1", ".----", 6., 7.),
];

pub fn find(code: &str) -> Option<&'static Node> {
    TREE.iter().find(|n| n.code == code)
}

pub fn code_of(letter: char) -> Option<&'static str> {
    TREE.iter().find(|n| n.letter == letter.to_string()).map(|n| n.code)
}

/// A text as Morse: for each step, when it ends, whether the tone is on, which path is lit
/// and which character of the text it belongs to.
/// Anything that is not a character counts as a word gap.
pub fn score(text: &str, start: Instant) -> Vec<(Instant, bool, String, usize)> {
    let (mut steps, mut t) = (Vec::new(), start);
    let mut step = |units: u32, on: bool, lit: &str, at: usize| {
        t += UNIT * units;
        steps.push((t, on, lit.to_string(), at));
    };
    for (at, ch) in text.chars().enumerate() {
        let Some(code) = code_of(ch) else {
            step(4, false, "", at); // 4 + the letter gap = 7 units
            continue;
        };
        for i in 1..=code.len() {
            let lit = &code[..i];
            step(if lit.ends_with('-') { 3 } else { 1 }, true, lit, at);
            step(1, false, lit, at);
        }
        step(2, false, code, at); // 1 above + 2 = letter gap
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    /// International Morse code, written down independently of the tree.
    const ITU: [(char, &str); 36] = [
        ('A', ".-"),
        ('B', "-..."),
        ('C', "-.-."),
        ('D', "-.."),
        ('E', "."),
        ('F', "..-."),
        ('G', "--."),
        ('H', "...."),
        ('I', ".."),
        ('J', ".---"),
        ('K', "-.-"),
        ('L', ".-.."),
        ('M', "--"),
        ('N', "-."),
        ('O', "---"),
        ('P', ".--."),
        ('Q', "--.-"),
        ('R', ".-."),
        ('S', "..."),
        ('T', "-"),
        ('U', "..-"),
        ('V', "...-"),
        ('W', ".--"),
        ('X', "-..-"),
        ('Y', "-.--"),
        ('Z', "--.."),
        ('0', "-----"),
        ('1', ".----"),
        ('2', "..---"),
        ('3', "...--"),
        ('4', "....-"),
        ('5', "....."),
        ('6', "-...."),
        ('7', "--..."),
        ('8', "---.."),
        ('9', "----."),
    ];

    #[test]
    fn matches_international_morse() {
        for (letter, code) in ITU {
            assert_eq!(code_of(letter), Some(code), "{letter}");
        }
    }

    #[test]
    fn every_node_hangs_off_another_node() {
        for n in TREE {
            assert!(n.code.len() == 1 || find(&n.code[..n.code.len() - 1]).is_some(), "{}", n.code);
        }
    }

    #[test]
    fn nothing_shares_a_code_or_a_spot() {
        for (i, a) in TREE.iter().enumerate() {
            for b in &TREE[i + 1..] {
                assert_ne!(a.code, b.code);
                assert!((a.col, a.row) != (b.col, b.row), "{} and {}", a.code, b.code);
            }
        }
    }

    #[test]
    fn lines_run_straight_and_never_through_a_node() {
        for n in TREE {
            let (pc, pr) = n.parent();
            assert!(n.col == pc || n.row == pr, "{} is diagonal", n.code);
            for other in TREE {
                let between = |x: f32, a: f32, b: f32| x > a.min(b) && x < a.max(b);
                let crosses = (n.col == pc && other.col == pc && between(other.row, n.row, pr))
                    || (n.row == pr && other.row == pr && between(other.col, n.col, pc));
                assert!(!crosses, "the line to {} runs through {}", n.code, other.code);
            }
        }
    }

    #[test]
    fn playback_timing() {
        let start = Instant::now();
        let units = |text| score(text, start).last().map_or(0, |(end, ..)| (*end - start).as_millis() / 100);
        assert_eq!(units("E"), 4); // a dot, a gap, and the rest of the letter gap
        assert_eq!(units("A B"), 24); // 8 + 4 + 12
    }
}
