use ratatui::{DefaultTerminal, Frame};

fn main() -> std::io::Result<()> {
    ratatui::run(app) // start the app
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop { // gameloop
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(()); // stop the game as soon as key pressed
        }
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area());
}
