mod app;
mod spotify;

use anyhow::Result;
use app::{App, AppState};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::Duration};

#[tokio::main]
async fn main() -> Result<()> {
    // ターミナルUI初期化
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    
    // アプリ作成
    let mut app = App::new();
    
    // メインループ
    loop {
        // UI描画
        terminal.draw(|frame| frame.render_widget(&app, frame.area()))?;
        
        // 状態に応じた処理
        match app.state {
            AppState::Authenticating => {
                // 認証処理
                app.authenticate().await?;
            }
            AppState::Running => {
                // Spotify情報更新
                app.update().await?;
            }
            _ => {}
        }
        
        // イベント処理
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // キーが押されたときのみ処理
                if key.kind == KeyEventKind::Press {
                    match app.state {
                        AppState::CredentialsSelection => {
                            match key.code {
                                KeyCode::Up => {
                                    if app.selected_index > 0 {
                                        app.selected_index -= 1;
                                    }
                                }
                                KeyCode::Down => {
                                    if app.selected_index < app.saved_credentials.len() {
                                        app.selected_index += 1;
                                    }
                                }
                                KeyCode::Enter => {
                                    app.confirm_selection();
                                }
                                KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                                    app.show_delete_confirmation();
                                }
                                KeyCode::Char('q') | KeyCode::Esc => {
                                    app.quit();
                                }
                                _ => {}
                            }
                        }
                        AppState::DeleteConfirmation => {
                            match key.code {
                                KeyCode::Left | KeyCode::Right => {
                                    app.toggle_delete_confirmation();
                                }
                                KeyCode::Enter => {
                                    app.confirm_delete()?;
                                }
                                KeyCode::Esc => {
                                    app.cancel_delete();
                                }
                                _ => {}
                            }
                        }
                        AppState::CredentialsInput => {
                            match key.code {
                                KeyCode::Char(c) => {
                                    app.handle_input_char(c);
                                }
                                KeyCode::Backspace => {
                                    app.handle_backspace();
                                }
                                KeyCode::Tab => {
                                    app.switch_field();
                                }
                                KeyCode::Enter => {
                                    app.submit_credentials()?;
                                }
                                KeyCode::Esc => {
                                    if app.saved_credentials.is_empty() {
                                        app.quit();
                                    } else {
                                        app.state = AppState::CredentialsSelection;
                                    }
                                }
                                _ => {}
                            }
                        }
                        AppState::Running => {
                            match key.code {
                                KeyCode::Char('q') | KeyCode::Esc => {
                                    app.quit();
                                }
                                KeyCode::Char(' ') => {
                                    app.toggle_timer();
                                }
                                _ => {}
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        
        // 終了チェック
        if app.state == AppState::Quitting {
            break;
        }
    }
    
    // 終了処理
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    
    println!("\n終了しました。");
    Ok(())
}
