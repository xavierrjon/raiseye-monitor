mod app;
mod collector;
mod metrics;
mod storage;
mod terminal;
mod ui;
mod worker;

use std::{io, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};

use app::App;
use terminal::AppTerminal;

fn main() -> io::Result<()> {
    let mut terminal = terminal::init()?;

    let app_result = run(&mut terminal);
    let restore_result = terminal::restore(&mut terminal);

    match (app_result, restore_result) {
        (Err(error), _) => Err(error),
        (Ok(()), Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

fn run(terminal: &mut AppTerminal) -> io::Result<()> {
    let mut app = App::new();

    while app.running {
        app.poll_metrics();

        terminal.draw(|frame| {
            ui::render(frame, &app);
        })?;

        if event::poll(Duration::from_millis(250))?
            && let Event::Key(key) = event::read()?
        {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => {
                    app.quit();
                }
                KeyCode::Right => {
                    app.next_screen();
                }
                KeyCode::Left => {
                    app.previous_screen();
                }
                _ => {}
            }
        }
    }

    Ok(())
}
