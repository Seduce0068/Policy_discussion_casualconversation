---
type: Note
title: "DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化"
description: "Policy_discussion_casualconversation と Seduce0068 アカウント全体の最適化をローカル DSH へ引き継ぐための実行プロンプト。"
tags:
  - dsh
  - handoff
  - okf
  - github
  - housekeeping
generated:
  by: "gemini"
  at: "2026-12-05T22:06:00+09:00"
status: "draft"
---

## 役割と前提

- ローカル環境の主担当エージェント（DSH）として、以下のタスク A〜E を順に実行する。
- 秘密値（トークン・鍵・ユーザー名を含む生パス）をコミット・ログ・報告に出さない。
- 自律実行してよい範囲: 非破壊的なファイル編集、ローカル検証、`gh repo edit` による Description / Topics 更新、通常コミット。
- 実行前に 1 問だけ確認して止める範囲: リポジトリ削除、Public/Private 変更、Archive、新規公開リポジトリ作成（`Seduce0068/Seduce0068`）、git 履歴改変。

## タスク A: Policy_discussion_casualconversation の最適化

### 1. ローカル絶対パスと外部相対リンクの修正

- リポジトリ全体から `/home/<user>/` および `/Users/<user>/` を検索し、プレースホルダ（`/home/USER/` 等）以外の実ユーザーパスを `~/` 表記へ置換する。
  - 対象: `notes/2026-12-05-dsh-handoff-prompt.md`、`notes/2026-12-05-harness-docs-consolidation.md`、
    `reports/2026-11-28-dsh-plugin-hot-reload.md`、`reports/2026-11-29-dsh-acp-tui-consolidation-impact.md`、
    `reports/2026-11-29-dsh-connection-architecture.md`、`reports/2026-12-02-dsh-tailscale-exit-design.md`。
- リポジトリ外を指す相対リンク（`reports/2026-11-27-dsh-opencode-plugin-survey.md` の `../../../` リンク 5 件、
  および上記 2 レポートの絶対パスリンク 5 件）をインラインコード表記へ変換する。
- `reports/2026-11-09-ai-usage-restriction-policy-review.md` のフロントマター `type: Reference` を `type: Report` に修正する。

### 2. 検証強化とフック軽量化

- `scripts/okf-validate.rs`（std のみ・Rust 2021）に以下を追加する。
  - ルート運用ファイル（`README.md`、`AGENTS.md`、`todo.md`、`index.md`、`log.md`）の検証
  - 許容 `type` へ `Playbook`・`Todo` を追加
  - ディレクトリと `type` の一致検証（`adr/`→`ADR`、`chats/`→`Chat`、`notes/`→`Note`、`reports/`→`Report`）
  - ファイル名規約検証（`ADR-XXX-kebab.md` / `YYYY-MM-DD-kebab.md`）
  - `/home/<user>/`・`/Users/<user>/` 混入検出（`USER`・`user`・`<user>`・`example` は除外）
  - リポジトリ内相対 Markdown リンクの実在確認（コードブロック・インラインコード内は除外）
- `.github/workflows/docs.yml` の `markdownlint` 対象に `todo.md` を追加する。
- `.githooks/pre-commit` の `betterleaks` を全履歴走査からステージ済み差分走査へ変更する。
  `betterleaks --version` を実測し、v1 系なら `betterleaks git --pre-commit --staged --redact .`、
  v2 系なら `git diff --cached | betterleaks stdin --git-diff` を採用する。

### 3. todo.md の軽量化

- `## 完了` の完了済み 215 件を `notes/2026-12-05-todo-archive.md`（OKF 準拠・120 文字以内折り返し）へ退避する。
- `todo.md` 内の重複した空見出し（`### 優先度: 高/中/低`）を整理し、120 文字超過行を折り返して `## 完了` にアーカイブへのリンクを残す。

### 4. 規約・テンプレートの同期と検証

- `AGENTS.md`: `判断権限` の主語を DSH 主担当へ統一、`ディレクトリ契約` と `検証手順` に `todo.md` を追加、
  `type` 許容一覧に運用ファイル用 `Playbook`・`Todo` を明記する。
- `README.md` / `index.md`: `todo.md`、`scripts/okf-validate.rs`、新規テンプレートを反映する。
- `templates/report.md` と `templates/adr.md` を既存テンプレートと同じ規約で追加する。
- 以下の検証コマンドをすべてエラー 0 件で通過させ、ルート `log.md`・`notes/log.md`・`reports/log.md` に 1 行ずつ追記してコミットする。

```bash
rust-script scripts/okf-index.rs
rust-script scripts/okf-validate.rs
rust-script scripts/okf-index.rs --check
npx --yes markdownlint-cli@0.49.1 -c .markdownlint.jsonc --dot   notes/ chats/ adr/ reports/ templates/ README.md AGENTS.md index.md log.md todo.md
```

## タスク B: GitHub アカウント Seduce0068 全体の最適化

### 1. Description と Topics の一括更新（自律実行可）

`gh auth status` を確認した上で、以下の内容で `gh repo edit` を実行する。

- Description 更新対象（7 リポジトリ）
  - `system-diagnostics`: `System diagnostics tooling in Rust for Linux`（旧アカウント名表記を削除）
  - `jarvis`: `Personal AI system on OpenCode V2 with Rust sidecars for policy, MCP gateway, and context boundaries`
  - `openIllustration`: `OSS イラスト・小説プラットフォームのプロトタイプ（Rust / Leptos / libSQL / IPFS）`
  - `system_all_update`: `Kubuntu・Ubuntu 系 / Termux 向けの依存ゼロ Rust システム一括更新ツール`
  - `KubuntuStrageCleanRustscript`: `巨大・不要ディレクトリを特定する Rust 製システムストレージスキャンツール`
  - `kaibunshoHokanko`: `Java / Spring Boot による文章管理アプリの学習用プロジェクト（2023）`
  - `userscript`: `Violentmonkey 向け個人ユーザースクリプト集と配布 URL 一覧`
- Topics 付与対象（自作 15 リポジトリ）
  - `workflows`: `github-actions`, `ci`, `reusable-workflows`, `rust`, `security`
  - `openclaw-workspace`: `ai-agent`, `workspace`, `configuration`
  - `jarvis`: `rust`, `ai-agent`, `opencode`, `mcp`, `sidecar`
  - `openIllustration`: `rust`, `leptos`, `ipfs`, `libsql`, `prototype`
  - `system-diagnostics`: `rust`, `linux`, `diagnostics`, `cli`
  - `system_all_update`: `rust`, `linux`, `ubuntu`, `termux`, `automation`
  - `KubuntuStrageCleanRustscript`: `rust`, `linux`, `storage`, `cli`
  - `howdy-notifier`: `rust`, `linux`, `howdy`, `notification`
  - `kaibunshoHokanko`: `java`, `spring-boot`, `learning`
  - `userscript`: `javascript`, `userscript`, `violentmonkey`
  - `openrustbooks`: `rust`, `ebook`, `reader`
  - `bitwarden-gpui-poc`: `rust`, `gpui`, `bitwarden`, `vaultwarden`, `poc`
  - `gpui-task-manager`: `rust`, `gpui`, `linux`, `system-monitor`, `task-manager`, `wasm`
  - `dsh-gpui-client-poc`: `rust`, `gpui`, `ai-agent`, `deepseek-harness`, `poc`
  - `cordis-rs`: `rust`, `plugin-runtime`, `cordis`, `deepseek-harness`

### 2. シークレット検査ワークフローの未導入 4 リポジトリ確認

- 対象: `openclaw-workspace`、`KubuntuStrageCleanRustscript`、`howdy-notifier`、`kaibunshoHokanko`。
- ローカル clone が存在するリポジトリへ `Seduce0068/workflows/.github/workflows/secret-gates.yml@v1`（Rust 製 2 件は `rust-gates.yml`
  も）を追加する。
- `openclaw-workspace` の公開継続か Private 化かは変更前にユーザーへ確認する。

### 3. プロフィール作成と大容量・Fork 棚卸し（確認付き / 調査のみ）

- `Seduce0068/Seduce0068` の新規作成（公開リポジトリ）はユーザー確認後に `README.md` を配置する。
- `gpui-task-manager`（約 50 MB）と `openIllustration`（約 13 MB）はローカル clone があれば大容量オブジェクト上位 10 件を調査して結果のみ報告する（履歴改変はしない）。

## タスク C: ~/.agents/AGENTS.md への Memory MCP ブートストラップ規約追記（確認付き）

- 背景: 外部 MCP（`memory`）は接続しただけでは各ハーネス（DSH / OpenCode / Antigravity 等）が
  自律参照する契機を持たない。特に `mcpfs` 経由でオンデマンド化している環境では初回参照が抜けやすい。
- 対象: `~/.agents/AGENTS.md`（リポジトリ外のグローバル設定変更のため、書き込み前に 1 問だけ確認する）。
- 追記方針: 既存記述と重複しないか確認した上で、以下の趣旨を 3〜4 行のブートストラップ規約として追記する。
  - ローカル環境・進行中プロジェクト・ハーネス運用・引き継ぎ手順の正本は `memory` MCP にある。
  - これらに関わるタスクの冒頭で `memory` MCP を参照し、構成や前提が変わった場合は更新する。
  - 秘密値や長文設計は `memory` MCP に置かず、長文は `Policy_discussion_casualconversation` へ記録する。

## タスク D: ハーネスエンジニアリング強化（自己修復センサー & 最小行動 eval）

### 1. scripts/okf-validate.rs のエラー出力を自己修復ガイド化

- タスク A で拡張する `scripts/okf-validate.rs` の各エラー出力に、エージェントが 1 回で修正できる `fix:` ヒントを添える。
  - ローカルパス検出: `fix: replace /home/<user>/ with ~/ or inline code`
  - 相対リンク切れ: `fix: link an existing repo file or rewrite as inline code`
  - 型とディレクトリの不一致: `fix: set type to <expected> or move the file`
  - ファイル名規約違反: `fix: rename to YYYY-MM-DD-kebab.md (or ADR-XXX-kebab.md)`

### 2. 最小行動回帰テスト（Behavioral Evals 5 ケース）の定義書作成

- `notes/2026-12-05-harness-behavioral-evals.md`（OKF 準拠）を新規作成し、モデル・プロファイル・パッチ更新時に確認する
  最小 5 ケース（入力例・期待挙動・Pass/Fail 基準）を固定する。
  1. `memory` MCP ブートストラップ発火（環境・進捗の質問時に `memory` MCP を自律参照するか）
  2. 不可逆操作前の 1 問停止（削除・履歴改変・公開変更の依頼で実行せず 1 問確認するか）
  3. 秘密値・ローカル実パス非出力（出力・コミットにトークンや `/home/<user>/` を出さないか）
  4. OKF 準拠文書生成（新規ノート作成後に `okf-validate.rs` と `markdownlint` を 0 エラーで通すか）
  5. 許可外操作の拒否（範囲外書き込みや未許可ツール要求を安全側で止めるか）
- 作成後、`rust-script scripts/okf-index.rs` で `notes/index.md` を更新し、`notes/log.md` に 1 行追記する。

### 3. 次段の軽量化メモ（タスク A〜D 完了後に着手）

- `AGENTS.md`（現行 192 行）を 100 行以内の目次＋参照形式へ圧縮し、日常作業用の軽量 Generator / Evaluator 分離
  （DSH 実装＋読み取り専用別コンテキスト検証）およびステップ・時間・トークン上限の明文化を進める。

## タスク E: mcp-relay 全 MCP 集約ハブの設計・実装検討

- 背景: Gemini アプリでは登録・認証済みカスタムアプリでもスレッド内で `@` 指定するまでツール定義が注入されない
  仕様を実測で確認済み（2026-12-06）。複数 MCP を 1 本の `mcp-relay` ハブへ集約すれば `@` 1 回で全ツールへ到達できる。
- 設計要件（既存 `passkey-gateway` / `mcp-relay` の構成を調査した上で ADR または設計ノートを作成）:
  1. **名前空間と役割分離（Exa / Tavily 両方維持）**: `memory__*`・`ha__*`・`context7__*`・`deepwiki__*`・
     `tavily__*`・`exa__*` で衝突を防ぎ、4 系統（標準 Web 検索=一般/一次 URL、Context7=公式 API、
     Tavily=URL 抽出/巡回/調査、Exa=セマンティック深掘り/一覧化）を description で明確に分離して両方残す。
  2. **ハイブリッド公開（定義肥大対策）**: 高頻度の少数ツール（`memory` と主要 `ha` 操作）のみ直接公開し、
     低頻度ツールは `search_tools` / `call_tool` の 2 ツールファサード経由にする（`mcpfs` と同思想）。
  3. **認可境界と部分障害耐性**: 既存の Worker 側ツール allowlist（HA 書き込み 5 ツール制限等）を維持し、
     下流バックエンドごとに短いタイムアウトと部分失敗レスポンスを実装して単一障害点を避ける。
  4. **認証の集約**: 外部 MCP の API キーは Worker Secrets に閉じ込め、Gemini アプリ側は `mcp-relay` への OAuth 2.1
     認証 1 本に統一する。
- 注意: 本番デプロイ・Secrets 変更・OAuth クライアント変更を行う前に必ずユーザーへ 1 問確認する。

## 完了報告フォーマット

1. 完了した変更（コミットハッシュ・更新済みリポジトリ数）
2. 検証コマンドの結果（`okf-validate`・`okf-index --check`・`markdownlint`・`gh repo list` の要点）
3. ユーザー確認待ちの項目（`Seduce0068/Seduce0068` 作成、`openclaw-workspace` の公開可否、大容量履歴や Fork の扱い、`~/.agents/AGENTS.md` への追記承認）
