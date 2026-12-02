# morse-rust

![THERE IS NO HOPE played in Morse, each letter lit in the color of the beeping node](docs/playback.gif)

Learn Morse code, a tree of nodes that lights up the path as
you key. Tap for a dot, hold for a dash.

## Run

```
cargo run --release
```

Works on Linux and Windows. Linux needs PipeWire (`pw-cat`) for the beep, Windows
uses the default audio device. No audio, no beep, same as your social life.

## Use

- **Space:** tap for a dot (blue), hold for a dash (orange).
- **Pause:** a short one ends the letter, a long one ends the word.
- **Backspace** deletes, **Tab** shows the codes (hidden by default, no cheating).
- **Type a text and press Enter** to see and hear it played, the letter in play lit like its node. **Esc** stops it.
- Letters, digits, and the German Ö, Ü and CH that sit on the way to them.

## Test

```
cargo test
```
