use crate::spotify::{fetch_current_track, TrackInfo};
use anyhow::Result;
use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Span,
    widgets::{Block, Borders, Gauge, Paragraph, Widget},
};
use rspotify::AuthCodeSpotify;
use std::{sync::Arc, time::Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    CredentialsSelection,
    CredentialsInput,
    DeleteConfirmation,
    Authenticating,
    Running,
    Quitting,
}

impl Default for AppState {
    fn default() -> Self {
        Self::CredentialsSelection
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputField {
    ClientId,
    ClientSecret,
}

pub struct App {
    pub state: AppState,
    pub start_time: Instant,
    pub spotify: Option<Arc<AuthCodeSpotify>>,
    pub track_info: Option<DisplayTrackInfo>,
    pub last_spotify_update: Instant,
    pub timer_paused: bool,
    pub paused_elapsed: std::time::Duration,
    pub pause_start: Option<Instant>,
    pub saved_credentials: Vec<crate::spotify::SavedCredentials>,
    pub selected_index: usize,
    pub client_id_input: String,
    pub client_secret_input: String,
    pub current_field: InputField,
    pub status_message: String,
    pub delete_target_index: usize,
    pub delete_confirmation_yes: bool,
}

#[derive(Clone)]
pub struct DisplayTrackInfo {
    pub track: TrackInfo,
    pub last_update: Instant,
}

impl DisplayTrackInfo {
    fn new(track: TrackInfo) -> Self {
        Self {
            track,
            last_update: Instant::now(),
        }
    }
    
    fn get_current_progress(&self) -> u32 {
        if self.track.is_playing {
            let elapsed_ms = self.last_update.elapsed().as_millis() as u32;
            (self.track.progress_ms + elapsed_ms).min(self.track.duration_ms)
        } else {
            self.track.progress_ms
        }
    }
    
    fn update(&mut self, new_track: TrackInfo) {
        self.track = new_track;
        self.last_update = Instant::now();
    }
}

impl App {
    pub fn new() -> Self {
        let saved_credentials = crate::spotify::load_all_credentials().unwrap_or_default();
        let state = if saved_credentials.is_empty() {
            AppState::CredentialsInput
        } else {
            AppState::CredentialsSelection
        };
        
        Self {
            state,
            start_time: Instant::now(),
            spotify: None,
            track_info: None,
            last_spotify_update: Instant::now(),
            timer_paused: true,  // 起動時は停止状態
            paused_elapsed: std::time::Duration::ZERO,
            pause_start: Some(Instant::now()),  // 停止状態で開始
            saved_credentials,
            selected_index: 0,
            client_id_input: String::new(),
            client_secret_input: String::new(),
            current_field: InputField::ClientId,
            status_message: String::new(),
            delete_target_index: 0,
            delete_confirmation_yes: true,
        }
    }
    
    pub fn show_delete_confirmation(&mut self) {
        if self.selected_index < self.saved_credentials.len() {
            self.delete_target_index = self.selected_index;
            self.delete_confirmation_yes = true;
            self.state = AppState::DeleteConfirmation;
        }
    }
    
    pub fn toggle_delete_confirmation(&mut self) {
        self.delete_confirmation_yes = !self.delete_confirmation_yes;
    }
    
    pub fn cancel_delete(&mut self) {
        self.state = AppState::CredentialsSelection;
    }
    
    pub fn handle_credentials_selection(&mut self, index: usize) {
        if index < self.saved_credentials.len() {
            self.selected_index = index;
        } else {
            // 新規登録を選択
            self.state = AppState::CredentialsInput;
            self.client_id_input.clear();
            self.client_secret_input.clear();
            self.current_field = InputField::ClientId;
        }
    }
    
    pub fn handle_input_char(&mut self, c: char) {
        match self.current_field {
            InputField::ClientId => self.client_id_input.push(c),
            InputField::ClientSecret => self.client_secret_input.push(c),
        }
    }
    
    pub fn handle_backspace(&mut self) {
        match self.current_field {
            InputField::ClientId => { self.client_id_input.pop(); }
            InputField::ClientSecret => { self.client_secret_input.pop(); }
        }
    }
    
    pub fn switch_field(&mut self) {
        self.current_field = match self.current_field {
            InputField::ClientId => InputField::ClientSecret,
            InputField::ClientSecret => InputField::ClientId,
        };
    }
    
    pub fn submit_credentials(&mut self) -> Result<()> {
        if self.client_id_input.is_empty() || self.client_secret_input.is_empty() {
            self.status_message = "Client IDとClient Secretを入力してください".to_string();
            return Ok(());
        }
        
        // Client IDをハッシュ化してユニークIDとして使用
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.client_id_input.hash(&mut hasher);
        let id = format!("{:x}", hasher.finish());
        
        let new_creds = crate::spotify::SavedCredentials {
            id,
            client_id: self.client_id_input.clone(),
            client_secret: self.client_secret_input.clone(),
        };
        
        self.saved_credentials.push(new_creds);
        crate::spotify::save_all_credentials(&self.saved_credentials)?;
        self.selected_index = self.saved_credentials.len() - 1;
        self.state = AppState::Authenticating;
        self.status_message = "認証情報を保存しました".to_string();
        
        Ok(())
    }
    
    pub fn confirm_selection(&mut self) {
        if self.selected_index < self.saved_credentials.len() {
            self.state = AppState::Authenticating;
        } else {
            // 新規登録を選択
            self.state = AppState::CredentialsInput;
            self.client_id_input.clear();
            self.client_secret_input.clear();
            self.current_field = InputField::ClientId;
        }
    }
    
    pub fn confirm_delete(&mut self) -> Result<()> {
        if self.delete_confirmation_yes && self.delete_target_index < self.saved_credentials.len() {
            // 削除する認証情報のIDを取得
            let creds_id = self.saved_credentials[self.delete_target_index].id.clone();
            
            // 認証情報を削除
            self.saved_credentials.remove(self.delete_target_index);
            crate::spotify::save_all_credentials(&self.saved_credentials)?;
            
            // 紐づくトークンファイルも削除
            if let Err(e) = crate::spotify::delete_token(&creds_id) {
                eprintln!("トークンファイルの削除に失敗しました: {}", e);
            }
            
            // 選択インデックスを調整
            if self.selected_index >= self.saved_credentials.len() && self.selected_index > 0 {
                self.selected_index -= 1;
            }
            
            self.status_message = "認証情報を削除しました".to_string();
            
            // 全て削除された場合は入力画面へ
            if self.saved_credentials.is_empty() {
                self.state = AppState::CredentialsInput;
            } else {
                self.state = AppState::CredentialsSelection;
            }
        } else {
            self.state = AppState::CredentialsSelection;
        }
        Ok(())
    }
    
    pub async fn authenticate(&mut self) -> Result<()> {
        if self.selected_index < self.saved_credentials.len() {
            let creds = &self.saved_credentials[self.selected_index];
            match crate::spotify::initialize_spotify_with_credentials(creds).await {
                Ok(spotify) => {
                    self.spotify = Some(spotify);
                    self.state = AppState::Running;
                    self.status_message = "認証成功!".to_string();
                }
                Err(e) => {
                    self.status_message = format!("認証失敗: {}", e);
                    self.state = AppState::CredentialsSelection;
                }
            }
        }
        Ok(())
    }
    
    pub async fn update(&mut self) -> Result<()> {
        // 2秒ごとにSpotify情報を更新
        if self.last_spotify_update.elapsed().as_secs() >= 2 {
            if let Some(ref spotify) = self.spotify {
                if let Some(track) = fetch_current_track(spotify).await? {
                    if let Some(ref mut info) = self.track_info {
                        info.update(track);
                    } else {
                        self.track_info = Some(DisplayTrackInfo::new(track));
                    }
                } else {
                    self.track_info = None;
                }
            }
            self.last_spotify_update = Instant::now();
        }
        Ok(())
    }
    
    pub fn quit(&mut self) {
        self.state = AppState::Quitting;
    }
    
    pub fn toggle_timer(&mut self) {
        if self.timer_paused {
            // 再開
            if let Some(pause_start) = self.pause_start {
                self.paused_elapsed += pause_start.elapsed();
            }
            self.timer_paused = false;
            self.pause_start = None;
        } else {
            // 一時停止
            self.timer_paused = true;
            self.pause_start = Some(Instant::now());
        }
    }
    
    pub fn get_elapsed_time(&self) -> std::time::Duration {
        if self.timer_paused {
            // 一時停止中は、pause_startまでの経過時間を返す
            if let Some(pause_start) = self.pause_start {
                pause_start.duration_since(self.start_time) - self.paused_elapsed
            } else {
                self.start_time.elapsed() - self.paused_elapsed
            }
        } else {
            // 実行中は、現在までの経過時間から停止時間を引く
            self.start_time.elapsed() - self.paused_elapsed
        }
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        match self.state {
            AppState::CredentialsSelection => self.render_credentials_selection(area, buf),
            AppState::CredentialsInput => self.render_credentials_input(area, buf),
            AppState::DeleteConfirmation => self.render_delete_confirmation(area, buf),
            AppState::Authenticating => self.render_authenticating(area, buf),
            AppState::Running => self.render_running(area, buf),
            AppState::Quitting => {},
        }
    }
}

impl App {
    fn render_credentials_selection(&self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([
            Constraint::Length(3),   // タイトル
            Constraint::Min(0),      // 選択リスト
            Constraint::Length(3),   // ステータス
        ]);
        let chunks = layout.split(area);
        
        // タイトル
        Paragraph::new("Calm Reading - Spotify Now Playing")
            .bold()
            .alignment(Alignment::Center)
            .fg(Color::Green)
            .block(Block::default().borders(Borders::ALL))
            .render(chunks[0], buf);
        
        // 選択リスト
        let mut list_text = String::from("登録されている認証情報:\n\n");
        for (i, creds) in self.saved_credentials.iter().enumerate() {
            let prefix = if i == self.selected_index { "> " } else { "  " };
            let id_preview = if creds.client_id.len() > 20 {
                format!("{}...", &creds.client_id[..20])
            } else {
                creds.client_id.clone()
            };
            list_text.push_str(&format!("{}{}. {}\n", prefix, i + 1, id_preview));
        }
        list_text.push_str(&format!(
            "{}{}. 新しい認証情報を登録\n\n[上下キー] 選択  [Enter] 決定  [Ctrl+D] 削除  [Q/Esc] 終了",
            if self.selected_index == self.saved_credentials.len() { "> " } else { "  " },
            self.saved_credentials.len() + 1
        ));
        
        Paragraph::new(list_text)
            .alignment(Alignment::Left)
            .fg(Color::Cyan)
            .block(Block::default().borders(Borders::ALL).title("認証情報の選択"))
            .render(chunks[1], buf);
        
        // ステータスメッセージ
        if !self.status_message.is_empty() {
            Paragraph::new(self.status_message.clone())
                .alignment(Alignment::Center)
                .fg(Color::Yellow)
                .block(Block::default().borders(Borders::ALL))
                .render(chunks[2], buf);
        }
    }
    
    fn render_credentials_input(&self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([
            Constraint::Length(3),   // タイトル
            Constraint::Length(5),   // Client ID入力
            Constraint::Length(5),   // Client Secret入力
            Constraint::Min(0),      // 説明
            Constraint::Length(3),   // ステータス
        ]);
        let chunks = layout.split(area);
        
        // タイトル
        Paragraph::new("Calm Reading - 認証情報の登録")
            .bold()
            .alignment(Alignment::Center)
            .fg(Color::Green)
            .block(Block::default().borders(Borders::ALL))
            .render(chunks[0], buf);
        
        // Client ID入力
        let id_color = if matches!(self.current_field, InputField::ClientId) { Color::Yellow } else { Color::White };
        Paragraph::new(self.client_id_input.clone())
            .fg(id_color)
            .block(Block::default().borders(Borders::ALL).title("Client ID"))
            .render(chunks[1], buf);
        
        // Client Secret入力
        let secret_color = if matches!(self.current_field, InputField::ClientSecret) { Color::Yellow } else { Color::White };
        Paragraph::new(self.client_secret_input.clone())
            .fg(secret_color)
            .block(Block::default().borders(Borders::ALL).title("Client Secret"))
            .render(chunks[2], buf);
        
        // 説明
        let instructions = "Spotify Developer Dashboard で取得した情報を入力してください\n\
                            https://developer.spotify.com/dashboard\n\n\
                            [Tab] フィールド切替  [Enter] 登録  [Esc] キャンセル";
        Paragraph::new(instructions)
            .alignment(Alignment::Center)
            .fg(Color::Gray)
            .render(chunks[3], buf);
        
        // ステータスメッセージ
        if !self.status_message.is_empty() {
            Paragraph::new(self.status_message.clone())
                .alignment(Alignment::Center)
                .fg(Color::Red)
                .block(Block::default().borders(Borders::ALL))
                .render(chunks[4], buf);
        }
    }
    
    fn render_delete_confirmation(&self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([
            Constraint::Length(3),   // タイトル
            Constraint::Min(0),      // 確認メッセージ
            Constraint::Length(5),   // Yes/No選択
        ]);
        let chunks = layout.split(area);
        
        // タイトル
        Paragraph::new("削除の確認")
            .bold()
            .alignment(Alignment::Center)
            .fg(Color::Red)
            .block(Block::default().borders(Borders::ALL))
            .render(chunks[0], buf);
        
        // 確認メッセージ
        let cred_preview = if self.delete_target_index < self.saved_credentials.len() {
            let creds = &self.saved_credentials[self.delete_target_index];
            if creds.client_id.len() > 30 {
                format!("{}...", &creds.client_id[..30])
            } else {
                creds.client_id.clone()
            }
        } else {
            "不明".to_string()
        };
        
        let message = format!(
            "以下の認証情報を削除しますか？\n\n{}\n\n削除すると元に戻せません。",
            cred_preview
        );
        
        Paragraph::new(message)
            .alignment(Alignment::Center)
            .fg(Color::White)
            .render(chunks[1], buf);
        
        // Yes/No選択
        let yes_color = if self.delete_confirmation_yes { Color::Yellow } else { Color::Gray };
        let no_color = if !self.delete_confirmation_yes { Color::Yellow } else { Color::Gray };
        
        let selection = format!(
            "{}  [ {} ]  Yes     [ {} ]  No\n\n[左右キー] 選択  [Enter] 決定  [Esc] キャンセル",
            if self.delete_confirmation_yes { ">" } else { " " },
            if self.delete_confirmation_yes { "X" } else { " " },
            if !self.delete_confirmation_yes { "X" } else { " " }
        );
        
        Paragraph::new(selection)
            .alignment(Alignment::Center)
            .fg(if self.delete_confirmation_yes { yes_color } else { no_color })
            .block(Block::default().borders(Borders::ALL))
            .render(chunks[2], buf);
    }
    
    fn render_authenticating(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new("認証中...\n\nブラウザで認証を完了してください")
            .bold()
            .alignment(Alignment::Center)
            .fg(Color::Yellow)
            .render(area, buf);
    }
    
    fn render_running(&self, area: Rect, buf: &mut Buffer) {
        // タイトル行と、その下のメインコンテンツに分割
        let main_layout = Layout::vertical([
            Constraint::Length(3),  // タイトル
            Constraint::Min(0),     // メインコンテンツ
        ]);
        let main_chunks = main_layout.split(area);
        
        // タイトル
        self.render_title(main_chunks[0], buf);
        
        // メインコンテンツを左右に分割
        let content_layout = Layout::horizontal([
            Constraint::Percentage(60),  // Spotify情報（左）
            Constraint::Percentage(40),  // 経過時間（右）
        ]);
        let content_chunks = content_layout.split(main_chunks[1]);
        
        // 左側: Spotify情報
        self.render_spotify_section(content_chunks[0], buf);
        
        // 右側: 経過時間
        self.render_timer_section(content_chunks[1], buf);
    }
    
    fn render_title(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new("Spotify Now Playing")
            .bold()
            .alignment(Alignment::Center)
            .fg(Color::Green)
            .block(Block::default().borders(Borders::ALL))
            .render(area, buf);
    }
    
    fn render_spotify_section(&self, area: Rect, buf: &mut Buffer) {
        let layout = Layout::vertical([
            Constraint::Length(3),  // 曲名
            Constraint::Length(3),  // アーティスト
            Constraint::Length(3),  // アルバム
            Constraint::Length(3),  // プログレスバー
            Constraint::Min(0),     // 残り
        ]);
        let chunks = layout.split(area);
        
        if let Some(ref display_info) = self.track_info {
            let track = &display_info.track;
            let current_progress_ms = display_info.get_current_progress();
            
            // 曲名
            Paragraph::new(format!("{}", track.name))
                .bold()
                .fg(Color::Cyan)
                .block(Block::default().borders(Borders::ALL).title("曲名"))
                .render(chunks[0], buf);
            
            // アーティスト
            Paragraph::new(format!("{}", track.artist))
                .fg(Color::Yellow)
                .block(Block::default().borders(Borders::ALL).title("アーティスト"))
                .render(chunks[1], buf);
            
            // アルバム
            Paragraph::new(format!("{}", track.album))
                .fg(Color::Magenta)
                .block(Block::default().borders(Borders::ALL).title("アルバム"))
                .render(chunks[2], buf);
            
            // プログレスバー
            self.render_progress_bar(track, current_progress_ms, chunks[3], buf);
        } else {
            Paragraph::new("再生中の曲がありません\n\nSpotifyで音楽を再生してください")
                .alignment(Alignment::Center)
                .fg(Color::Gray)
                .block(Block::default().borders(Borders::ALL).title("Spotify"))
                .render(chunks[0], buf);
        }
    }
    
    fn render_timer_section(&self, area: Rect, buf: &mut Buffer) {
        let elapsed = self.get_elapsed_time();
        let hours = elapsed.as_secs() / 3600;
        let minutes = (elapsed.as_secs() % 3600) / 60;
        let seconds = elapsed.as_secs() % 60;
        
        let status = if self.timer_paused { "[停止中]" } else { "[実行中]" };
        
        let time_text = if hours > 0 {
            format!("{}:{:02}:{:02}", hours, minutes, seconds)
        } else {
            format!("{}:{:02}", minutes, seconds)
        };
        
        let content = format!(
            "{}\n\n{}\n\n[Space] 一時停止/再開\n[Q/Esc] 終了",
            status, time_text
        );
        
        let text_color = if self.timer_paused { Color::Red } else { Color::Cyan };
        
        Paragraph::new(content)
            .alignment(Alignment::Center)
            .fg(text_color)
            .block(Block::default().borders(Borders::ALL).title("経過時間"))
            .render(area, buf);
    }
    
    fn render_progress_bar(&self, track: &TrackInfo, current_progress_ms: u32, area: Rect, buf: &mut Buffer) {
        let status = if track.is_playing { "[再生中]" } else { "[一時停止]" };
        
        let progress_secs = current_progress_ms / 1000;
        let duration_secs = track.duration_ms / 1000;
        
        let progress_min = progress_secs / 60;
        let progress_sec = progress_secs % 60;
        let duration_min = duration_secs / 60;
        let duration_sec = duration_secs % 60;
        
        let ratio = if track.duration_ms > 0 {
            current_progress_ms as f64 / track.duration_ms as f64
        } else {
            0.0
        };
        
        let label = Span::styled(
            format!(
                "{} {}:{:02} / {}:{:02}",
                status, progress_min, progress_sec, duration_min, duration_sec
            ),
            Style::default().bold().fg(Color::White),
        );
        
        Gauge::default()
            .block(Block::default().borders(Borders::ALL).title("再生状態"))
            .gauge_style(Style::default().fg(Color::Green))
            .ratio(ratio)
            .label(label)
            .use_unicode(true)
            .render(area, buf);
    }
}
