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

            handle_key(&mut app, key.code);
        }
    }

    Ok(())
}

fn handle_key(app: &mut App, code: KeyCode) {
    match code {
        KeyCode::Char('q') => {
            app.quit();
        }
        KeyCode::Esc => {
            if app.show_help {
                app.show_help = false;
            } else {
                app.quit();
            }
        }
        KeyCode::Right => {
            app.next_screen();
        }
        KeyCode::Left => {
            app.previous_screen();
        }
        KeyCode::Char('?') => {
            app.toggle_help();
        }
        KeyCode::Char(c @ '1'..='5') => {
            let number = (c as u8 - b'0') as usize;
            if let Some(screen) = app::Screen::from_number(number) {
                app.select_screen(screen);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Screen;

    fn test_app() -> App {
        App::with_metrics(crate::metrics::MetricsSnapshot::default())
    }

    #[test]
    fn numeric_shortcuts_select_screens_one_through_five() {
        let mut app = test_app();
        for (key, expected) in [
            ('1', Screen::Overview),
            ('2', Screen::Processes),
            ('3', Screen::Memory),
            ('4', Screen::Storage),
            ('5', Screen::Network),
        ] {
            handle_key(&mut app, KeyCode::Char(key));
            assert_eq!(app.current_screen, expected);
            assert!(app.running);
        }

        // Out-of-range numbers do not change screen.
        handle_key(&mut app, KeyCode::Char('6'));
        assert_eq!(app.current_screen, Screen::Network);
    }

    #[test]
    fn arrow_keys_cycle_screens() {
        let mut app = test_app();
        handle_key(&mut app, KeyCode::Left);
        assert_eq!(app.current_screen, Screen::Network);
        handle_key(&mut app, KeyCode::Right);
        assert_eq!(app.current_screen, Screen::Overview);
        handle_key(&mut app, KeyCode::Right);
        assert_eq!(app.current_screen, Screen::Processes);
    }

    #[test]
    fn help_shortcut_toggles_and_esc_closes_before_quitting() {
        let mut app = test_app();
        handle_key(&mut app, KeyCode::Char('?'));
        assert!(app.show_help);
        assert!(app.running);

        handle_key(&mut app, KeyCode::Esc);
        assert!(!app.show_help);
        assert!(app.running);

        handle_key(&mut app, KeyCode::Esc);
        assert!(!app.running);
    }

    #[test]
    fn q_quits_application() {
        let mut app = test_app();
        handle_key(&mut app, KeyCode::Char('q'));
        assert!(!app.running);
    }
}
