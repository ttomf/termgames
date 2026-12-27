mod app;
mod games;
mod widgets;

use std::time::Instant;

use app::App;

fn main() -> std::io::Result<()> {
    if let Ok((w, h)) = crossterm::terminal::size() {
        if w < 42 || h < 22 {
            eprintln!(
                "Warning: minimum recommended size is 42x22 cells, but you have only {w}x{h}. Some games will be cropped and won't work. Press Enter to continue..."
            );
            let _ = std::io::stdin().read_line(&mut String::new());
        }
    }

    ratatui::run(|terminal| {
        let mut app = App::new();

        let mut last_tick = Instant::now();

        while !app.quit {
            app.handle_events()?;

            if last_tick.elapsed() >= app.get_tick_rate() {
                app.update();
                last_tick = Instant::now();
            }

            terminal.draw(|frame| app.render(frame))?;
        }

        Ok(())
    })
}
