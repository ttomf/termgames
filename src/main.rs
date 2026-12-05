mod app;
mod games;
mod widgets;

use app::App;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut app = App::new();

        while !app.quit {
            terminal.draw(|frame| app.render(frame))?;
            app.update();
            app.handle_events()?;
        }

        Ok(())
    })
}
