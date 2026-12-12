## madrix-tui

a Rust TUI remake of [madrix](https://alimad.itch.io/madrix)

<img width="800" height="450" alt="image" src="https://cdn.alimad.co/f/static/2026-12-12_19-58-05-ezgif.com-video-to-gif-converter.gif" />

madrix (released July 21, 2024) was originally a submission to [lame jam 41](https://itch.io/jam/lame-jam-41/rate/2841097) where the theme was `eggs`, and was also submitted to [Melon Jam 5](https://itch.io/jam/melonjam5/rate/2841097) with additions, the theme there was `flow`. Watch the host of lame jam (tor) review it [here](https://www.twitch.tv/videos/2204586719?t=01h10m10s)!

## the idea

madrix is a game where characters are falling from the top of the screen. you have to type the character before it touches the bottom shield. once a character touches it, the shield breaks, causing the next character passing through the same spot to end the game. there are also powerup characters that allow replenishing the shield.

## additions

since the submission to Melon Jam 5, here are the few additions im planning to make to the game:
- the whole thing is remade into a TUI. that makes it run much faster than in-browser, also considering the fact that its made in Rust!
- if the user types the wrong key, spawn a fiery character that drops at twice the speed. this fixes the main issue that tor had noticed
- the game no longer hurts your eyes (probably)
- have a better score window, and a high score storage

## installation

```sh
cargo install madrix
```

make sure to have cargo in your PATH, then run `madrix` in the terminal to play.

[releases](https://github.com/Alimadcorp/madrix-tui/releases/latest)

## building manually

### install Cargo if you dont have it already:

on windows, download and run [rustup](https://rust-lang.org/install.html)

on linux or mac:
```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### compiling manually:

```sh
git clone https://github.com/Alimadcorp/madrix-tui
cd madrix-tui
cargo run
```

## contributing:

`src/main.rs` and `Cargo.toml` are the only source files. make edits and open a pull request. if i dont merge it in a few days, just email me here: `ali@alimad.co`. `sketch.js` is actually the web game which this is a remake of :P

## screenshots

<img width="1366" height="768" alt="image" src="https://github.com/user-attachments/assets/709e5127-867d-41f2-9389-ad1ea9a8dbc2" />

<img width="1366" height="768" alt="image" src="https://github.com/user-attachments/assets/48193e8d-6f82-4816-b754-826e447d0e87" />

made with <3 by Muhammad Ali
