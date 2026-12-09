// madrix-tui
// rewrite of the p5js game Madrix (https://alimad.itch.io/madrix)
// written by Muhammad Ali
// December 10th, 2026
// github: https://github.com/Alimadcorp/madrix-tui

// bring ratatui and crossterm items into scope
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::Rect, style::{Color, Modifier, Style, Stylize}, widgets::Widget,
};
// bring math and time utilities into scope
use std::io;

struct Game {
    exit: bool,
    w: usize,
    h: usize,
}

impl Game {
    // constructor
    fn new(w: usize, h:usize) -> Self {
        let mut game = Self {
            exit: false,
            w, h
        };
        game.resize(w, h);
        game
    }

    // main loop
    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        // game loop
        while !self.exit {
            break;
        }
        Ok(())
    }

    // update width and height on resize
    fn resize(&mut self, w: usize, h: usize) {
        self.w = w.max(1);
        self.h = h.max(1);
    }
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| {
        let size = terminal.size()?;
        let mut game = Game::new(size.width as usize, size.height as usize);
        game.run(terminal)
    })
}
