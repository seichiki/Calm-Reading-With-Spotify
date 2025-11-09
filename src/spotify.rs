use anyhow::Result;
use axum::{extract::Query, response::Html, routing::get, Router};
use rspotify::{
    model::PlayableItem,
    prelude::*,
    scopes, AuthCodeSpotify, Credentials, OAuth, Token,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::time::sleep;

const REDIRECT_URI: &str = "http://127.0.0.1:8888/callback";

/// トークン保存用の構造体
#[derive(Serialize, Deserialize)]
struct SavedToken {
    access_token: String,
    refresh_token: Option<String>,
    expires_at: Option<i64>,
}

/// 保存された認証情報
#[derive(Serialize, Deserialize, Clone)]
pub struct SavedCredentials {
    pub id: String,  // ユニークID（client_idのハッシュ値を使用）
    pub client_id: String,
    pub client_secret: String,
}

/// Spotifyトラック情報
#[derive(Default, Clone)]
pub struct TrackInfo {
    pub name: String,
    pub artist: String,
    pub album: String,
    pub is_playing: bool,
    pub progress_ms: u32,
    pub duration_ms: u32,
}

/// 設定ディレクトリパスを取得
fn get_config_dir() -> Result<PathBuf> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| anyhow::anyhow!("設定ディレクトリが見つかりません"))?;
    let app_dir = config_dir.join("calm_reading");
    fs::create_dir_all(&app_dir)?;
    Ok(app_dir)
}

/// 認証情報ファイルのパスを取得
fn get_credentials_path() -> Result<PathBuf> {
    Ok(get_config_dir()?.join("credentials.json"))
}

/// トークンを保存するファイルパスを取得（認証情報ごとに個別）
fn get_token_path(creds_id: &str) -> Result<PathBuf> {
    Ok(get_config_dir()?.join(format!("token_{}.json", creds_id)))
}

/// 認証情報を読み込み（複数対応）
pub fn load_all_credentials() -> Result<Vec<SavedCredentials>> {
    let path = get_credentials_path()?;
    if !path.exists() {
        return Ok(Vec::new());
    }
    
    let json = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&json)?)
}

/// 認証情報を保存（複数対応）
pub fn save_all_credentials(creds_list: &[SavedCredentials]) -> Result<()> {
    let path = get_credentials_path()?;
    let json = serde_json::to_string_pretty(creds_list)?;
    fs::write(path, json)?;
    Ok(())
}

/// 特定の認証情報に紐づくトークンファイルを削除
pub fn delete_token(creds_id: &str) -> Result<()> {
    // 認証情報ごとのトークンファイルを削除
    let path = get_token_path(creds_id)?;
    if path.exists() {
        fs::remove_file(path)?;
    }
    
    // rspotifyが作成するspotify_token.jsonも削除
    let spotify_token_path = get_config_dir()?.join("spotify_token.json");
    if spotify_token_path.exists() {
        fs::remove_file(spotify_token_path)?;
    }
    
    Ok(())
}

/// トークンをファイルに保存
fn save_token(token: &Token, creds_id: &str) -> Result<()> {
    let saved = SavedToken {
        access_token: token.access_token.clone(),
        refresh_token: token.refresh_token.clone(),
        expires_at: token.expires_at.map(|t| t.timestamp()),
    };
    let json = serde_json::to_string_pretty(&saved)?;
    let path = get_token_path(creds_id)?;
    fs::write(path, json)?;
    Ok(())
}

/// トークンをファイルから読み込み
fn load_token(creds_id: &str) -> Result<Option<Token>> {
    let path = get_token_path(creds_id)?;
    if !path.exists() {
        return Ok(None);
    }
    
    let json = fs::read_to_string(path)?;
    let saved: SavedToken = serde_json::from_str(&json)?;
    
    let expires_at = saved.expires_at.map(|t| {
        chrono::DateTime::from_timestamp(t, 0)
            .unwrap_or_else(|| chrono::Utc::now())
    });
    
    Ok(Some(Token {
        access_token: saved.access_token,
        refresh_token: saved.refresh_token,
        expires_at,
        expires_in: chrono::Duration::seconds(3600),
        scopes: scopes!("user-read-currently-playing", "user-read-playback-state"),
    }))
}

/// 保存された認証情報からCredentialsを作成
fn get_spotify_credentials(creds: &SavedCredentials) -> Credentials {
    Credentials::new(&creds.client_id, &creds.client_secret)
}

/// Spotify クライアントを作成
fn create_spotify_client(creds: Credentials) -> Result<AuthCodeSpotify> {
    let oauth = OAuth {
        redirect_uri: REDIRECT_URI.to_string(),
        scopes: scopes!("user-read-currently-playing", "user-read-playback-state"),
        ..Default::default()
    };
    
    let spotify = AuthCodeSpotify::new(creds, oauth);
    Ok(spotify)
}

/// OAuth認証フローを開始
async fn start_auth_flow(spotify: &AuthCodeSpotify) -> Result<()> {
    let auth_url = spotify.get_authorize_url(false)?;
    println!("\n以下のURLをブラウザで開いてください:");
    println!("{}\n", auth_url);
    
    // クロスプラットフォーム対応のブラウザ起動
    if let Err(e) = webbrowser::open(&auth_url) {
        eprintln!("ブラウザの起動に失敗しました: {}", e);
        eprintln!("手動で上記のURLを開いてください。");
    }
    
    Ok(())
}

/// コールバックのクエリパラメータ
#[derive(Deserialize)]
struct CallbackQuery {
    code: String,
}

/// OAuth認証サーバーを起動してトークンを取得
async fn run_auth_server(spotify: Arc<AuthCodeSpotify>, creds_id: String) -> Result<()> {
    let spotify_clone = Arc::clone(&spotify);
    let token_received = Arc::new(Mutex::new(false));
    let token_received_clone = Arc::clone(&token_received);
    let creds_id_clone = creds_id.clone();
    
    let app = Router::new()
        .route("/callback", get(move |Query(query): Query<CallbackQuery>| {
            let spotify = Arc::clone(&spotify_clone);
            let token_received = Arc::clone(&token_received_clone);
            let creds_id = creds_id_clone.clone();
            
            async move {
                match spotify.request_token(&query.code).await {
                    Ok(()) => {
                        if let Ok(token_guard) = spotify.token.lock().await {
                            if let Some(token) = token_guard.as_ref() {
                                if let Err(e) = save_token(token, &creds_id) {
                                    eprintln!("トークン保存エラー: {}", e);
                                }
                            }
                        }
                        *token_received.lock().unwrap() = true;
                        Html("<h1>認証成功！</h1><p>ターミナルに戻ってください。</p>")
                    }
                    Err(e) => {
                        eprintln!("トークン取得エラー: {}", e);
                        Html("<h1>認証失敗</h1><p>エラーが発生しました。</p>")
                    }
                }
            }
        }));
    
    let addr = SocketAddr::from(([127, 0, 0, 1], 8888));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    
    println!("認証サーバーを起動しました: http://127.0.0.1:8888");
    
    let server = axum::serve(listener, app);
    let server_handle = tokio::spawn(async move {
        let _ = server.await;
    });
    
    for _ in 0..120 {
        sleep(Duration::from_millis(1000)).await;
        if *token_received.lock().unwrap() {
            break;
        }
    }
    
    server_handle.abort();
    Ok(())
}

/// 現在再生中のトラック情報を取得
pub async fn fetch_current_track(spotify: &AuthCodeSpotify) -> Result<Option<TrackInfo>> {
    match spotify.current_playing(None, None::<Vec<_>>).await {
        Ok(Some(playing)) => {
            if let Some(item) = playing.item {
                match item {
                    PlayableItem::Track(track) => {
                        let name = track.name;
                        let artist = track
                            .artists
                            .iter()
                            .map(|a| a.name.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let album = track.album.name;
                        let progress_ms = playing.progress.map(|d| d.num_milliseconds() as u32).unwrap_or(0);
                        let duration_ms = track.duration.num_milliseconds() as u32;
                        
                        Ok(Some(TrackInfo {
                            name,
                            artist,
                            album,
                            is_playing: playing.is_playing,
                            progress_ms,
                            duration_ms,
                        }))
                    }
                    PlayableItem::Episode(episode) => {
                        Ok(Some(TrackInfo {
                            name: episode.name,
                            artist: episode.show.name,
                            album: "Podcast".to_string(),
                            is_playing: playing.is_playing,
                            progress_ms: playing.progress.map(|d| d.num_milliseconds() as u32).unwrap_or(0),
                            duration_ms: episode.duration.num_milliseconds() as u32,
                        }))
                    }
                }
            } else {
                Ok(None)
            }
        }
        Ok(None) => Ok(None),
        Err(e) => {
            eprintln!("トラック情報取得エラー: {}", e);
            Ok(None)
        }
    }
}

/// 指定された認証情報でSpotifyクライアントを初期化
pub async fn initialize_spotify_with_credentials(creds: &SavedCredentials) -> Result<Arc<AuthCodeSpotify>> {
    // Spotifyクライアントを作成
    let credentials = get_spotify_credentials(creds);
    let spotify = Arc::new(create_spotify_client(credentials)?);
    
    // 認証情報のIDに基づいてトークンを読み込むか、新規認証
    if let Ok(Some(token)) = load_token(&creds.id) {
        if let Ok(mut token_guard) = spotify.token.lock().await {
            *token_guard = Some(token);
        }
    } else {
        start_auth_flow(&spotify).await?;
        run_auth_server(Arc::clone(&spotify), creds.id.clone()).await?;
    }
    
    // トークンの確認
    if let Ok(token_guard) = spotify.token.lock().await {
        if token_guard.is_none() {
            return Err(anyhow::anyhow!("認証に失敗しました"));
        }
    } else {
        return Err(anyhow::anyhow!("トークンのロックに失敗しました"));
    }
    
    Ok(spotify)
}
