use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind}; // crossterm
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

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        // gameloop
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(()); // stop the game as soon as key pressed
        }
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area());
}
