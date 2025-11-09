# 🎵 Calm Reading - Spotify Now Playing (TUI)

ratatuiを使った、Spotifyで現在再生中の曲情報を表示するターミナルUIアプリケーションです。

## ✨ 機能

### Spotify再生情報（左側）
- 🎵 **リアルタイム表示**: 現在再生中の曲名を表示
- 👤 **アーティスト情報**: アーティスト名を表示
- 💿 **アルバム情報**: アルバム名を表示
- ⏯️ **再生状態**: 再生中/一時停止を表示
- 📊 **プログレスバー**: 再生時間と進捗を視覚化
- 🔄 **自動更新**: 2秒ごとに情報を自動更新

### 経過時間タイマー（右側）
- ⏱️ **起動時間表示**: アプリ起動からの経過時間を表示（初期状態は停止）
- ⏯️ **一時停止/再開**: スペースキーで時間を停止・再開可能
- 🎨 **状態表示**: 実行中は水色、停止中は赤色で表示

### 認証情報管理
- 💾 **複数アカウント対応**: 複数のSpotify認証情報を登録・管理可能
- 🔐 **UI内で認証情報入力**: .envファイル不要、アプリ内で簡単に認証情報を追加
- 🗑️ **安全な削除機能**: Ctrl+Dで認証情報を削除（確認ダイアログ付き）
- 🔄 **認証情報ごとのトークン管理**: 各認証情報に個別のトークンファイルを保存

### その他
- 🎨 **左右分割レイアウト**: Spotify情報と経過時間を見やすく配置
- � **単一実行ファイル**: `calm_reading.exe`をダウンロードするだけで使用可能

## � 配布用実行ファイルの使い方

### 1. Spotify Developer Dashboardでアプリを作成

1. [Spotify Developer Dashboard](https://developer.spotify.com/dashboard) にアクセス
2. **"Create app"** をクリック
3. 以下の情報を入力:
   - **App name**: `Calm Reading TUI`（任意）
   - **App description**: `Terminal UI for Spotify`（任意）
   - **Redirect URI**: `http://127.0.0.1:8888/callback` ⚠️ **必須！**
   - **API/SDKs**: "Web API" にチェック
4. "Save" で保存
5. アプリの設定画面から **Client ID** と **Client Secret** をコピー

### 2. アプリケーションを起動

1. `calm_reading.exe`をダブルクリック、またはターミナルから実行
2. 認証情報入力画面が表示されます
3. **Tab**キーでClient IDとClient Secretの入力欄を切り替え
4. コピーした**Client ID**と**Client Secret**を入力
5. **Enter**キーで保存して認証へ
6. ブラウザが開くので、Spotifyアカウントでログイン
7. 認証完了後、ターミナルに戻ると曲情報が表示されます

### 3. 2回目以降の起動

- 保存された認証情報から選択できます
- 複数の認証情報を登録している場合は、**↑/↓**キーで選択
- **Enter**キーで選択した認証情報を使用

## 🎮 使い方

### 認証情報選択画面
- **↑/↓**: 認証情報を選択
- **Enter**: 選択した認証情報で起動
- **Ctrl+D**: 選択した認証情報を削除（確認ダイアログが表示されます）
- **Q/Esc**: 終了

### 認証情報入力画面
- **Tab**: Client IDとClient Secretの入力欄を切り替え
- **文字入力**: 認証情報を入力
- **Backspace**: 文字を削除
- **Enter**: 認証情報を保存して認証へ
- **Esc**: 認証情報選択画面に戻る（登録済みの認証情報がある場合）

### 削除確認画面
- **←/→**: Yes/Noを選択
- **Enter**: 削除を実行
- **Esc**: キャンセル

### メイン画面
- **スペースキー**: 経過時間タイマーの一時停止/再開
  - 実行中：水色で表示
  - 停止中：赤色で表示（初期状態）
- **Q または ESC**: アプリを終了
- Spotify情報は**2秒ごとに自動更新**されます

## 💾 データの保存場所

認証情報とトークンは以下の場所に自動的に保存されます：
- **Windows**: `%APPDATA%\calm_reading\`
  - `credentials.json` - 認証情報
  - `token_*.json` - 各認証情報ごとのトークン
  - `spotify_token.json` - Spotifyライブラリのキャッシュ

## 🔧 開発者向け

### ビルド

```powershell
# デバッグビルド
cargo build

# リリースビルド（配布用）
cargo build --release
```

リリースビルドの実行ファイルは `target\release\calm_reading.exe` に生成されます

## 🎵 表示内容

```
┌─────────────────────────────────────┐
│      🎵 Spotify Now Playing        │
└─────────────────────────────────────┘
┌─曲名────────────────────────────────┐
│ ♪ Song Title                       │
└─────────────────────────────────────┘
┌─アーティスト─────────────────────────┐
│ 👤 Artist Name                     │
└─────────────────────────────────────┘
┌─アルバム────────────────────────────┐
│ 💿 Album Name                      │
└─────────────────────────────────────┘
┌─再生状態────────────────────────────┐
│ ▶️ 再生中 1:05 / 3:00             │
│ ████████░░░░░░░░░░░░ 35%           │
└─────────────────────────────────────┘
```

## 🔧 トラブルシューティング

### 環境変数が認識されない

PowerShellを**再起動**してください。または新しいターミナルセッションを開いてください。

### 認証エラー

1. Redirect URIが正しく設定されているか確認（`http://127.0.0.1:8888/callback`）
2. Client IDとClient Secretが正しいか確認
3. トークンファイルを削除して再認証: 
   ```powershell
   Remove-Item "$env:APPDATA\..\Local\calm_reading\spotify_token.json"
   ```

**注意**: Spotify Developer Dashboardでは `localhost` ではなく `127.0.0.1` を使用してください。

### ビルドエラー

依存関係を更新してみてください:

```powershell
cargo clean
cargo update
cargo build --release
```

### "曲が再生されていません" と表示される

1. Spotifyアプリで実際に曲を再生しているか確認
2. Spotify Web PlayerやSpotifyデスクトップアプリで再生してください
3. 数秒待ってから情報が更新されるのを待ちます

## 📁 ファイル構成

```
calm_reading/
├── Cargo.toml           # プロジェクト設定と依存関係
├── README.md            # このファイル
└── src/
    └── main.rs          # メインプログラム
```

### トークン保存場所

- **Windows**: `%APPDATA%\calm_reading\spotify_token.json`
- **macOS**: `~/Library/Application Support/calm_reading/spotify_token.json`
- **Linux**: `~/.config/calm_reading/spotify_token.json`

## 📦 依存関係

- `ratatui` - ターミナルUIフレームワーク
- `crossterm` - クロスプラットフォームターミナル操作
- `rspotify` - Spotify Web API クライアント（Authorization Code Flow対応）
- `tokio` - 非同期ランタイム
- `axum` - OAuth認証用Webサーバー
- `anyhow` - エラーハンドリング
- `serde` / `serde_json` - トークンのシリアライズ/デシリアライズ
- `dirs` - クロスプラットフォームディレクトリパス

## �️ セキュリティ

- トークンはローカルに保存されます（平文）
- Client SecretとClient IDは環境変数で管理
- アクセストークンは有効期限付き
- リフレッシュトークンは自動的に使用されます

⚠️ **注意**: トークンファイルには機密情報が含まれるため、他人と共有しないでください。

## 📝 今後の改善案

- [x] Authorization Code Flowの実装
- [x] 実際のSpotify APIとの連携
- [x] 自動更新機能
- [x] トークンの永続化
- [ ] キーボードショートカットでの再生コントロール
- [ ] アルバムアートワークの表示（ASCIIアート化）
- [ ] プレイリスト表示
- [ ] 歌詞表示
- [ ] 複数デバイス対応
- [ ] トークンの暗号化

## 💡 技術詳細

### OAuth認証フロー

1. アプリがSpotifyの認証URLを生成
2. ユーザーがブラウザでログイン
3. Spotifyが `http://localhost:8888/callback` にリダイレクト
4. ローカルサーバー（axum）がコールバックを受信
5. 認証コードをアクセストークンと交換
6. トークンをローカルファイルに保存

### API呼び出し

- `current_playing()` APIを2秒ごとに呼び出し
- レート制限を考慮した実装
- エラー時は前回の情報を表示し続ける

## � 配布方法

実行ファイルを他の人に配布する場合の手順：

### ビルド

```powershell
# リリースビルド
cargo build --release

# 実行ファイルの場所
# Windows: target\release\calm_reading.exe
# macOS/Linux: target/release/calm_reading
```

### 重要：配布時の注意事項

#### ✅ そのまま配布してOKなもの
- **実行ファイル** (`calm_reading.exe`)
- **REDIRECT_URI** (`http://127.0.0.1:8888/callback`) - **すべてのユーザーで共通使用可能**

#### ⚠️ 各ユーザーが個別に設定する必要があるもの
- **Spotify Developer アプリの登録** - 各自でアプリを作成
- **Client ID と Client Secret** - 各自の認証情報を使用
- **`.env` ファイル** - 各自で作成して設定

### なぜ REDIRECT_URI はそのままで良いのか？

`http://127.0.0.1:8888/callback` は**ローカルホスト**を指すアドレスです：

1. **ユーザーAがアプリを起動** → ユーザーAのPC上で8888ポートのサーバーが起動
2. **SpotifyがリダイレクT** → ユーザーAのブラウザを通じて、ユーザーAのPC（127.0.0.1:8888）に戻る
3. **ユーザーBが同じアプリを起動** → ユーザーBのPC上で8888ポートのサーバーが起動
4. **SpotifyがリダイレクT** → ユーザーBのブラウザを通じて、ユーザーBのPC（127.0.0.1:8888）に戻る

つまり、`127.0.0.1` は「自分のPC」を意味するため、誰が使っても**その人のローカルマシン**に正しく戻ります。

### 配布パッケージに含めるべきファイル

```
calm_reading/
├── calm_reading.exe      # 実行ファイル
├── README.md             # このファイル
└── .env.example          # 設定例（既に含まれています）
```

### ユーザーへの案内

配布する際は、ユーザーに以下を案内してください：

1. **Spotify Developer Dashboardでアプリを作成**（このREADMEの「セットアップ」セクション参照）
2. **`.env` ファイルを作成**し、自分の認証情報を設定
3. **Redirect URI** に `http://127.0.0.1:8888/callback` を設定（localhostではなく127.0.0.1）

## 🔒 セキュリティについて

- **Client Secret は公開しない**: `.env` ファイルはGitにコミットされません
- **トークンの保存場所**:
  - Windows: `%APPDATA%\calm_reading\spotify_token.json`
  - macOS: `~/Library/Application Support/calm_reading/spotify_token.json`
  - Linux: `~/.config/calm_reading/spotify_token.json`

## �📄 ライセンス

MIT License

## 🤝 貢献

プルリクエストやイシューを歓迎します！

## 🙏 謝辞

- [ratatui](https://github.com/ratatui-org/ratatui) - 素晴らしいTUIフレームワーク
- [rspotify](https://github.com/ramsayleung/rspotify) - Rust用Spotify APIクライアント
