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

impl App { // TODO: understand why this is
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        todo!();
    }
}

impl Widget for &App { // UHHHHHHHHHH
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" MY lil counter app ".bold());
        let instructions = Line::from(vec![
            " Decrement ".bold(),
            "<Left>".bold().bold(), // double bold??
            " Increment ".bold(),
            "<Right>".bold().bold(),
            " Quit ".bold(),
            "Q".bold().bold(),
        ]);
        let block = Block::bordered()
        .title(title.centered())
        .title_bottom(instructions.centered())
        .border_set(border::THICK);

        let counter_text = Text::from(vec![Line::from(vec!["Value: ".into(), self.counter.to_string().yellow(),])]);

        Paragraph::new(counter_text)
        .centered()
        .block(block)
        .render(area, buf); // uhhh
    }
}
