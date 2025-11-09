# Calm Reading

Spotifyで曲を聴きながら読書をしていませんか？どうせPCを使っているなら、画面がもったいないですよね？
これはそんな方におすすめのTUIです！このTUIは現在流れている音楽の情報と、ストップウォッチが表示されます。

## 対応プラットフォーム

- Windows 10/11
- Linux (Ubuntu, Fedora, Arch など)
- macOS

## 機能

- 現在再生中の曲名、アーティスト、アルバム名を表示
- 再生時間と進捗をプログレスバーで表示
- 起動からの経過時間を表示（スペースキーで一時停止/再開可能）
- 複数のSpotify認証情報を登録・管理可能
- 認証情報とトークンはペアで管理され、アカウントの切り替えが可能

## 使い方

### 1. Spotify Developer Dashboardでアプリを作成

1. [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) にアクセス
2. "Create app" をクリック
3. 以下の情報を入力:
   - App name: 任意（例: Calm Reading）
   - App description: 任意
   - Redirect URI: `http://127.0.0.1:8888/callback` （必須）
   - API/SDKs: "Web API" にチェック
4. "Save" で保存
5. アプリの設定画面から Client ID と Client Secret をコピー

### 2. アプリケーションを起動

1. `calm_reading.exe` を実行
2. 認証情報入力画面が表示されます
3. Tab キーで Client ID と Client Secret の入力欄を切り替え
4. コピーした Client ID と Client Secret を入力
5. Enter キーで保存して認証へ
6. ブラウザが開くので、Spotify アカウントでログイン
7. 認証完了後、ターミナルに戻ると曲情報が表示されます

### 3. 2回目以降の起動

- 保存された認証情報から選択できます
- 複数の認証情報を登録している場合は、上下キーで選択
- Enter キーで選択した認証情報を使用

## 操作方法

### 認証情報選択画面

- 上下キー: 認証情報を選択
- Enter: 選択した認証情報で起動
- Ctrl+D: 選択した認証情報を削除（確認ダイアログが表示されます）
- Q または Esc: 終了

### 認証情報入力画面

- Tab: Client ID と Client Secret の入力欄を切り替え
- 文字入力: 認証情報を入力
- Backspace: 文字を削除
- Enter: 認証情報を保存して認証へ
- Esc: 認証情報選択画面に戻る（登録済みの認証情報がある場合）

### 削除確認画面

- 左右キー: Yes/No を選択
- Enter: 削除を実行
- Esc: キャンセル

### メイン画面

- スペースキー: 経過時間タイマーの一時停止/再開
  - 実行中: 水色で表示
  - 停止中: 赤色で表示（初期状態）
- Q または Esc: 終了
- Spotify 情報は 2秒ごとに自動更新されます

## データの保存場所

認証情報とトークンは以下の場所に自動的に保存されます:

- Windows: `%APPDATA%\calm_reading\`
- Linux: `~/.config/calm_reading/`
- macOS: `~/Library/Application Support/calm_reading/`

保存されるファイル:
- `credentials.json` - 認証情報
- `token_*.json` - 各認証情報ごとのトークン
- `spotify_token.json` - Spotify ライブラリのキャッシュ

## 開発者向け

### ビルド

**Windows (PowerShell):**
```powershell
# デバッグビルド
cargo build

# リリースビルド（配布用）
cargo build --release
```

リリースビルドの実行ファイルは `target\release\calm_reading.exe` に生成されます。

**Linux / macOS:**
```bash
# デバッグビルド
cargo build

# リリースビルド（配布用）
cargo build --release
```

リリースビルドの実行ファイルは `target/release/calm_reading` に生成されます。

### 依存関係

- ratatui - ターミナル UI フレームワーク
- crossterm - クロスプラットフォームターミナル操作
- rspotify - Spotify Web API クライアント
- tokio - 非同期ランタイム
- axum - OAuth 認証用 Web サーバー
- anyhow - エラーハンドリング
- serde / serde_json - 認証情報とトークンのシリアライズ
- chrono - 時間操作
- webbrowser - クロスプラットフォームブラウザ起動
- dirs - プラットフォーム固有のディレクトリ取得
