# morse-rust

![FUC... and the K is already lit](docs/screenshot.png)

Learn Morse code on a laptop, using the one key on your keyboard that you have
definitely abused the most: **space**.

A software copy of a pocket Morse card: a tree of nodes that lights up the path as
you key. Tap for a dot, hold for a dash, and watch the tree decide whether you are
literate or just angry. The screenshot above is a perfectly innocent work in
progress. The K was about to happen. We do not discuss what comes next.

## Run it

```
cargo run --release
```

Linux, with PipeWire (`pw-cat`) for the beep. No PipeWire, no beep, same as your
social life.

## Keying

| You do | Morse calls it |
|---|---|
| tap space (< 200 ms) | dot |
| hold space (≥ 200 ms) | dash |
| pause 300 ms | end of letter |
| pause 1.5 s | end of word |
| Backspace | pretend it never happened |
| Tab | show the codes under the nodes (hidden by default, no cheating) |

Dots are blue circles, dashes are orange bars, and the path you are keying lights
up. The two nodes you can reach next are outlined, the rest of the tree calms down.
Walk off the tree and the key press is ignored, which is more mercy than Morse ever
showed the Titanic.

## Typing

Type a text on the keyboard (letters and digits, spaces too while you are typing),
press **Enter**, and the tree plays it back: lit path, beep, proper timing. Esc
stops it. Useful for hearing what you will be failing to key in a minute.

## Digits and other surprises

Digits are five symbols each, so bring stamina. Three nodes on the way to them are
real German characters (Ö, Ü and CH), because the digits needed company and
German was available.

Timing is standard Morse at 12 WPM (100 ms per unit), with a lazier word gap. Too
fast, too slow, or you just hate yourself? The constants are at the top of
`src/main.rs` and `src/morse.rs`.

## Hacking

```
cargo test
```

The tests check the tree against the international Morse table, that no two nodes
overlap, and that no line runs through a node. The layout is hand-made, so it
needed someone to nag it.

## Why

Because in an emergency, your phone will have no signal, no battery and no
sympathy, but you will have a knuckle. Statistically this is useful roughly never.
The background is pure black, so your OLED can enjoy the same existential void as
you do.
