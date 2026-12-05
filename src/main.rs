mod app;
mod games;
mod widgets;

use std::time::{Duration, Instant};

use app::App;

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        let mut app = App::new();

        let tick_rate = Duration::from_millis(1000 / 30);
        let mut last_tick = Instant::now();

        while !app.quit {
            app.handle_events()?;

            if last_tick.elapsed() >= tick_rate {
                app.update();
                last_tick = Instant::now();
            }

            terminal.draw(|frame| app.render(frame))?;
        }

        Ok(())
    })
}
