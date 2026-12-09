use crossterm::{event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, terminal}; // crossterm
use std::io; // input

use ratatui::{
    // recommended imports from the ratatui tutorial
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
    DefaultTerminal,
    Frame,
};

#[derive(Debug, Default)]
pub struct App { // store app state
    counter: u8,
    exit: bool,
}

fn main() -> io::Result<()> {
    ratatui::run(|terminal| App::default().run(terminal))
}

impl App { // TODO: understand why this is
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        todo!();
    }

    fn handle_events(&mut self) -> io::Result<()> {
        todo!();
    }
}
