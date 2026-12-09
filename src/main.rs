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
    counter: u64,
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

    // handle user input
    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            KeyCode::Left => self.count(-1),
            KeyCode::Right => self.count(1),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }

    fn count(&mut self, value: i64) {
        self.counter = self.counter.saturating_add_signed(value);
        // saturating_add_signed wont let the counter overflow when negative :>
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
            "Q ".bold().bold(),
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
