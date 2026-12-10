// madrix-tui
// rewrite of the p5js game Madrix (https://alimad.itch.io/madrix)
// written by Muhammad Ali
// December 10th, 2026
// github: https://github.com/Alimadcorp/madrix-tui

// bring ratatui and crossterm items into scope
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame, buffer::Buffer, layout::Rect, style::{Color, Modifier, Style}, widgets::Widget,
};
// bring math and time utilities into scope
use std::io;

// good morning gng :3c

struct TrailCell {
    ch: char,
    brightness: f32,
    color: Color
}

// storing the game state
struct Game {
    exit: bool,
    w: usize,
    h: usize,

    // two arrays for raindrops
    raindrops: Vec<f64>,
    raindrops2: Vec<f64>,
    // two for speed :)
    speeds: Vec<f64>,
    speeds2: Vec<f64>,
    // 1D array representing the entire grid
    // every cell has its own set character, that fades out as time passes
    trail: Vec<TrailCell> 
}

impl Game {
    // constructor
    fn new(w: usize, h:usize) -> Self {
        let mut game = Self {
            exit: false,
            w, h,
            raindrops: Vec::new(),
            raindrops2: Vec::new(),
            speeds: Vec::new(),
            speeds2: Vec::new(),
            trail: Vec::new()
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
