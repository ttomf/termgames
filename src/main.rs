mod app;
mod widgets;

use app::App;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut app = App::new();

        while !app.quit {
            terminal.draw(|frame| app.render(frame))?;
            app.handle_events()?;
        }

        Ok(())
    })
}
