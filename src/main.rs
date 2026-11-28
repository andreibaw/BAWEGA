mod adl;
mod app;
mod cli;
mod models;
mod profiles;
mod ui;

use adl::AdlSession;
use app::App;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::SetTitle;
use profiles::ProfileStore;
use std::io::stdout;
use std::time::{Duration, Instant};

fn main() {
    if let Some(code) = cli::try_run() {
        std::process::exit(code);
    }

    let session = match AdlSession::new() {
        Ok(s) => s,
        Err(err) => {
            eprintln!("Error: {}", err);
            eprintln!("\nPress Enter to exit...");
            let mut dummy = String::new();
            let _ = std::io::stdin().read_line(&mut dummy);
            std::process::exit(1);
        }
    };

    let (store, store_err) = match ProfileStore::load() {
        Ok(s) => (s, None),
        Err(e) => (ProfileStore::default(), Some(e)),
    };

    let _ = execute!(stdout(), SetTitle("BAWEGA - Vega 64/56 Tuner & Monitor"));

    let mut app = App::new(session, store, store_err);

    let res = ratatui::run(|terminal| -> std::io::Result<()> {
        let mut last_tick = Instant::now();

        loop {
            terminal.draw(|frame| ui::draw_ui(frame, &app))?;

            let tick_rate = Duration::from_millis(app.interval_ms());
            let timeout = if app.paused {
                Duration::from_millis(100)
            } else {
                tick_rate.saturating_sub(last_tick.elapsed())
            };

            if event::poll(timeout.min(Duration::from_millis(50)))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        if let Some(ref mut prompt) = app.text_prompt {
                            match key.code {
                                KeyCode::Char(c) => prompt.input.push(c),
                                KeyCode::Backspace => {
                                    prompt.input.pop();
                                }
                                KeyCode::Enter => app.commit_text_prompt(),
                                KeyCode::Esc => app.text_prompt = None,
                                _ => {}
                            }
                            continue;
                        }

                        if app.confirm_reset {
                            match key.code {
                                KeyCode::Char('y') | KeyCode::Char('Y') => {
                                    app.confirm_reset = false;
                                    app.reset_defaults();
                                }
                                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                    app.confirm_reset = false;
                                }
                                _ => {}
                            }
                            continue;
                        }

                        if app.confirm_delete_profile {
                            match key.code {
                                KeyCode::Char('y') | KeyCode::Char('Y') => {
                                    app.confirm_delete_profile = false;
                                    app.delete_selected_profile();
                                }
                                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                    app.confirm_delete_profile = false;
                                }
                                _ => {}
                            }
                            continue;
                        }

                        if let Some(ref mut buf) = app.typing_buf {
                            match key.code {
                                KeyCode::Char(c) if c.is_ascii_digit() => {
                                    if buf.len() < 6 {
                                        buf.push(c);
                                    }
                                }
                                KeyCode::Char('-') if buf.is_empty() => {
                                    buf.push('-');
                                }
                                KeyCode::Backspace => {
                                    buf.pop();
                                }
                                KeyCode::Enter => {
                                    let text = app.typing_buf.take().unwrap_or_default();
                                    if let Ok(val) = text.parse::<i32>() {
                                        app.set_numeric_current(val);
                                    }
                                }
                                KeyCode::Esc => {
                                    app.typing_buf = None;
                                }
                                _ => {}
                            }
                            continue;
                        }

                        if app.dropdown_open {
                            app.status_msg = None;
                            match key.code {
                                KeyCode::Esc | KeyCode::Char('f') | KeyCode::Char('F') => {
                                    app.dropdown_open = false;
                                }
                                KeyCode::Char('q') => break Ok(()),
                                KeyCode::Char('c')
                                    if key.modifiers.contains(KeyModifiers::CONTROL) =>
                                {
                                    break Ok(())
                                }
                                KeyCode::Up | KeyCode::Char('k') => app.dropdown_up(),
                                KeyCode::Down | KeyCode::Char('j') => app.dropdown_down(),
                                KeyCode::Enter => app.load_selected_profile(),
                                KeyCode::Char('a') | KeyCode::Char('A') => {
                                    app.apply_selected_profile()
                                }
                                KeyCode::Char('s') | KeyCode::Char('S') => {
                                    app.save_current_profile()
                                }
                                KeyCode::Char('n') | KeyCode::Char('N') => {
                                    app.open_new_profile_prompt()
                                }
                                KeyCode::Char('r') | KeyCode::Char('R') => {
                                    app.open_rename_prompt()
                                }
                                KeyCode::Char('d') | KeyCode::Char('D') | KeyCode::Delete => {
                                    if !app.store.profiles.is_empty() {
                                        app.confirm_delete_profile = true;
                                    }
                                }
                                _ => {}
                            }
                            continue;
                        }

                        app.status_msg = None;
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
                            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                break Ok(())
                            }
                            KeyCode::Char('f')
                            | KeyCode::Char('F')
                            | KeyCode::Char('l')
                            | KeyCode::Char('0') => app.toggle_dropdown(),
                            KeyCode::Char('s') | KeyCode::Char('S') => app.save_current_profile(),
                            KeyCode::Char('n') | KeyCode::Char('N') => {
                                app.open_new_profile_prompt()
                            }
                            KeyCode::Up | KeyCode::Char('k') => app.move_up(),
                            KeyCode::Down | KeyCode::Char('j') => app.move_down(),
                            KeyCode::Left | KeyCode::Char('h') => app.move_left(),
                            KeyCode::Right => app.move_right(),
                            KeyCode::Tab => {
                                if key.modifiers.contains(KeyModifiers::CONTROL) {
                                    app.switch_gpu();
                                } else {
                                    app.panel = (app.panel + 1) % 3;
                                    app.clamp_cursor();
                                }
                            }
                            KeyCode::Char('1') => {
                                app.panel = 0;
                                app.clamp_cursor();
                            }
                            KeyCode::Char('2') => {
                                app.panel = 1;
                                app.clamp_cursor();
                            }
                            KeyCode::Char('3') => {
                                app.panel = 2;
                                app.clamp_cursor();
                            }
                            KeyCode::Char('+') | KeyCode::Char('=') | KeyCode::Char(']') => {
                                app.adjust_current(1, false);
                            }
                            KeyCode::Char('-') | KeyCode::Char('_') | KeyCode::Char('[') => {
                                app.adjust_current(-1, false);
                            }
                            KeyCode::PageUp | KeyCode::Char('}') => {
                                app.adjust_current(1, true);
                            }
                            KeyCode::PageDown | KeyCode::Char('{') => {
                                app.adjust_current(-1, true);
                            }
                            KeyCode::Char(' ') => {
                                if let Some(t) = app.current_focus() {
                                    let (_, _, _, _, is_num) = app.target_info(t);
                                    if !is_num {
                                        app.adjust_current(1, false);
                                    }
                                }
                            }
                            KeyCode::Enter => {
                                if let Some(t) = app.current_focus() {
                                    let (_, _, _, _, is_num) = app.target_info(t);
                                    if is_num {
                                        app.typing_buf = Some(String::new());
                                    } else {
                                        app.adjust_current(1, false);
                                    }
                                }
                            }
                            KeyCode::Char('a') | KeyCode::Char('A') => app.apply(),
                            KeyCode::Char('u') | KeyCode::Char('U') => app.revert_edits(),
                            KeyCode::Char('x') | KeyCode::Char('X') => {
                                app.confirm_reset = true;
                            }
                            KeyCode::Char('p') | KeyCode::Char('P') => {
                                app.paused = !app.paused;
                            }
                            KeyCode::Char('r') | KeyCode::Char('R') => {
                                app.refresh_telemetry();
                                last_tick = Instant::now();
                            }
                            KeyCode::Char(',') => app.slower(),
                            KeyCode::Char('.') => app.faster(),
                            _ => {}
                        }
                    }
                }
            }

            if !app.paused && last_tick.elapsed() >= tick_rate {
                app.refresh_telemetry();
                last_tick = Instant::now();
            }
        }
    });

    if let Err(e) = res {
        eprintln!("TUI error: {}", e);
    }
}