---
type: Note
title: "マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ"
description: "DSH・OpenCode・T3・Orca・Pi・Muse・Gemini の棚卸し実測をもとに、実行履歴・認知・記憶・設定を PC ハブ（pc-bridge-gw）＋ Private Git で一元管理する設計と Phase 0〜2 実行計画を整理する"
tags:
  - multi-harness
  - pc-hub
  - ssot
  - pc-bridge
  - handoff
generated:
  by: "gemini-task"
  at: "2026-12-11T21:35:00+09:00"
status: "draft"
---

## 結論

全 8 環境（DSH / OpenCode / T3 Code / Orca / Pi / Antigravity / Muse / Gemini アプリ・Task）の
読み取り専用棚卸しから、**全環境が既存認証のまま到達できる共通経路は `pc-bridge-gw`（`Pc Gw` /
`Pc Bridge Mcp` / `pc-cli`）と `GitHub` の 2 系統のみ**であることが確定した。

したがって、新規の外部基盤を増やさず、**ローカル PC を単一ハブ（`pc-bridge-gw` 拡張＋Rust 日次集約バッチ）
とし、新規 Private Git リポジトリ（仮称 `Seduce0068/agent-hub`）を永続正本・PC 停止時フォールバックとする
4 領域 × 3 機密ティア構成**を採用する。Antigravity の詳細棚卸しはクオータ復活後に追記する。

## 棚卸し実測マトリクス（2026-12-11 時点）

秘密値・個人実値・ローカル実ユーザーパスは除外し、`~` 表記で統一している。

| 環境 | 稼働形態・主な実行基盤 | 実行履歴の所在・形式 | 記憶の所在 | 設定・スキル正本との接続 |
| --- | --- | --- | --- | --- |
| **DSH（DeepAI）** | PC 常駐（`dsh-web-agentrouter.service`, :3081）＋ systemd 30+ timer | `~/.dsh/sessions/` (`session.v4.jsonl.zstd`, 3.1GB) ＋ 索引 JSON（10,322 行）＋ `statev2.sqlite` | `Memory MCP`（12-04 停止）・`~/.mnemon`・`ragcore`（Qdrant） | `~/.agents/` 正本直結（64 スキル） |
| **OpenCode** | PC（CLI v2.5.1 / systemd :49374 / Desktop :49375） | `~/.local/share/opencode/opencode.db`（SQLite WAL, `session_v2` 420 件）＋ `opencode.log`（36MB） | `~/.opencode-mem`（526MB, 独立）。`Memory MCP` 未接続 | `~/.agents/` 同期済み（`mcp-sync` / `agents-sync` 差分 0） |
| **T3 Code** | PC Desktop（v0.1.15 → OpenCode v2.5.1 駆動） | `~/.t3/userdata/logs/*.ndjson` ＋ `renderer-history.ndjson` | OpenCode 側と共通 | OpenCode 側を継承 |
| **Orca** | PC（CLI 1.4.305 / デーモン 1.4.304、ACP 駆動） | `~/.config/orca/agent-session-domain.db`・`orchestration.db`・`main.trace.ndjson` | `~/.orca/bots/bot/MEMORY.md`（実質空） | 218〜219 スキル集約。独自 MCP 0 件 |
| **Pi** | PC 対話 TUI CLI（v1.9.1、常駐なし） | `~/.pi/agent/sessions/<cwd>/*.jsonl`（JSONL v3） | なし（セッション JSONL のみ） | `~/AGENTS.md` と `~/.agents/skills/` 直接読込。MCP は `radius` のみ |
| **Muse** | クラウド VM（`~` 永続）＋ アプリ（52〜53 コネクター）＋ `Pc Gw` | `muse-cli export-data`（ZIP）・`muse-cli history`・hook JSONL・`~/workspace/ops/` | `~/MEMORY.md` ＋ `~/memory/`（PII 混在） | `~/AGENTS.md` 等 ＋ カスタムスキル 9 件（手動同期） |
| **Gemini アプリ / Task** | クラウド（純正 17 連携＋カスタム MCP 8 件＋VM `pc-cli` / `gh` / `remote-mcp`） | 会話履歴ツール ＋ VM `~/work/` Git | 内蔵メモリ（6 トピック＋生活 PII）・`Memory MCP`・NotebookLM | カスタム指示 ＋ UI スキル 13 件（手動同期） |
| **Antigravity / Hermes** | PC（`agy` 1.5.29 / `hermes-gateway.service` は active_agents 0） | `~/.gemini/antigravity/` (`history.jsonl`, `conversation_summaries.db`) / `~/.hermes/cron/executions.db` | `Memory MCP`（agy 接続済み）・`brain` 17 件 | `~/.gemini/GEMINI.md`（symlink）。agy 詳細棚卸しはクオータ復活後に実施 |

### 実測で見つかった主なドリフト・運用課題（事実）

- **記憶の 7 系統分断と更新停止**: 共有 `Memory MCP` は 2026-12-03〜04 時点で更新が止まっており、
  Muse 側の最新進捗（運用キット観測延長 〜12-24）と乖離が発生している。
- **秘密情報の平文混入**: `~/.agents/mcp.json` の `memory` 定義に平文 Bearer、`dsh.env` に `KEY=`
  形式でない生トークン行が 2 行残存（Jarvis 4 プロセスは `bws run` で注入済み）。
- **設定ドリフト**: `~/.agents` 未コミット 35 件（Azure スキル 19 件が `.skill-lock.json` 未反映）、
  `~/.config/opencode/AGENTS.md` の別ファイル管理、`~/AGENTS.md` 二重注入、`~/.claude/skills` の
  リンク切れ 10/14 本、`opencode-mem.jsonc` の陳腐化、Gemini メモリ要約の旧 Python 方針残存。
- **運用アラート**: failed systemd user unit 4 件（`auto-update-user.service`,
  `repo-deps-update.service`, Bitwarden 旧 autostart, gpui-task-manager）、`dsh-health-report`
  終了コード 1（2026-12-11 07:31）、Orca CLI/デーモン 1 パッチ差（1.4.305 vs 1.4.304）、
  `opencode.log`（36MB）無ローテーション。

## 確定したハーネス布陣と役割・権限区分（2026-12-11 決定）

役割重複の評価結果を受け、管理対象をコア 6 系統へ絞り、Pi と Orca（Orca Bots 含む）を退役対象とする。

| ハーネス | 位置づけ | PC ハブ書き込み権限 | 扱い・補足 |
| --- | --- | --- | --- |
| **DSH** | **継続（主実行・定期基盤）** | **Read / Write** | systemd 30+ タイマーとローカル実行の主軸 |
| **OpenCode** | **継続（安定・無料枠補助）** | **Read / Write（集約対象）** | `jarvis` ゲート補助・CLI 実行。`T3 Code` の下位エンジン |
| **Gemini（アプリ / Task）** | **継続（設計・横断監査・PR）** | **Read / Write（`pc-cli` / `Pc Bridge Mcp`）** | 別枠の広い Neon クオータと NotebookLM を活用 |
| **Muse** | **継続（生活・外部コネクター）** | **Read / Write（`Pc Gw`）** | 52 コネクター・Echo 連携・cron 13 本を担当 |
| **Antigravity（`agy`）** | **継続（切り札）** | **Read / ログ回収** | クオータ復活後に詳細棚卸し。公式 `antigravity-acp` のみ利用 |
| **T3 Code** | **継続（統合操作盤・Android 承認）** | **Read / ログ回収（`~/.t3/`）** | 認知負荷が穏やかでモバイル承認に最適（テレメトリ停止推奨） |
| **Hermes** | **検証・待機枠（v1.0.0 正式版）** | **Read のみ（当面）** | 無人ターン保護が標準化済み。Muse / DSH と定期実行を二重化させない |
| **Pi / Orca（Orca Bots）** | **退役** | **なし（停止・整理対象）** | Pi は導入直後で代替可。Orca は開発 Bot が DSH / Hermes と重複 |

## 一元管理アーキテクチャ（4 領域 × 3 機密ティア）

### 機密ティアの厳格分離

| ティア | 対象データ | 正本（SSOT） | 共有・同期方針 |
| --- | --- | --- | --- |
| **Tier 0（Public）** | 共通行動規範（`AGENTS.md`）、共通 `SKILL.md`、MCP テンプレート | `Seduce0068/agents` | 機密ゼロ・PII ゼロ。生成器から各環境向け指示を出力してドリフトを防止 |
| **Tier 1（Private ハブ）** | 実行履歴（Ledger）、認知状態（進行中タスク・アラート）、技術・運用記憶 | PC ローカル ＋ Private Git（仮称 `Seduce0068/agent-hub`）＋ `Memory MCP` | 全環境が `pc-bridge-gw`（PC 稼働時）または Private Git（PC 停止時）で共有 |
| **Tier 2（Restricted）** | 氏名・居住地・家族・健康・食事・趣味・家計などの PII / 生活情報 | Gemini 内蔵メモリ・Muse 生活部・`~/.agents/profile/`（ローカル限定） | **Git・汎用実行ログ・技術ハーネスには一切同期しない** |

### 4 領域の統合設計

1. **実行したこと（Execution Ledger: `ledger/YYYY-MM.jsonl`）**
   - **Pull（日次 systemd timer・Rust 実装）**: DSH セッション索引 JSON・OpenCode `opencode.db`
     （ro 接続、`session_v2`）・T3 `*.ndjson`・Orca SQLite/NDJSON・Pi JSONL・Antigravity
     `history.jsonl`・`muse-cli export-data` から共通スキーマへ正規化。
   - **Push（リアルタイム）**: `pc-bridge-gw` の `hub.log_event` で Gemini Task・Muse・各ハーネスから
     完了時に 1 行追記。
2. **認知していること（Active State: `state/current.json` + `state/context.md`）**
   - グローバル `todo.md`・GitHub Open Issue/PR・Muse ゴール要約（Tier 1 項目のみ）・failed systemd
     units・直近 24h の実行サマリを Rust バッチで定期生成。
   - 各ハーネスはセッション開始時に `hub.get_state`（または Private Git の `state/context.md`）を参照する。
3. **記憶していること（Tier 1 技術・運用記憶）**
   - `pc-bridge-gw` に `hub.memory_search` / `hub.memory_upsert` を追加し、裏側で `Memory MCP` と
     `agent-hub/memory/` を同期する。
   - これにより `Memory MCP` 未接続の OpenCode / Pi / Orca / Muse からも単一トークン（`pc-bridge`）で
     読み書き可能になる。
   - `~/.opencode-mem`・`ragcore`・`~/.serena` はローカル高速検索インデックス（派生物・キャッシュ）として
     位置づける。
4. **設定していること（Config / Skills）**
   - `Seduce0068/agents` を唯一の正本とし、`bin/check.rs` 系統に Gemini カスタム指示・Muse
     `AGENTS.md`・`~/.config/opencode/AGENTS.md`・`.skill-lock.json` の差分検査を追加する。

### 共通実行ログ（`ledger/YYYY-MM.jsonl`）スキーマ案

```json
{
  "ts": "2026-12-11T21:35:00+09:00",
  "agent": "dsh|opencode|t3|orca|pi|antigravity|muse|gemini-task",
  "kind": "pr_created|pr_merged|task_done|audit|incident|cron|handoff",
  "repo": "Seduce0068/<repo>",
  "summary": "1行要約（秘密値・PII 禁止）",
  "artifacts": ["https://github.com/Seduce0068/..."],
  "state_change": "review_pending|done|blocked|none"
}
```

### `pc-bridge-gw`（`127.0.0.1:8088`）追加 4 ツール仕様案

既存の `PC_BRIDGE_ALLOW_ACTIONS` ゲート機構と Fail-Closed 原則に従い、書き込み系はスキーマ検証＋
サイズ上限＋秘密パターン拒否（`betterleaks` 相当または正規表現ガード）を必須とする。

| ツール名 | 種別 | 機能 | 安全境界 |
| --- | --- | --- | --- |
| `hub.get_state` | read-only | `state/current.json` / `state/context.md` と直近 N 件の Ledger を返す | 最大 64KB、Tier 1 のみ |
| `hub.log_event` | append-only | `ledger/YYYY-MM.jsonl` へ 1 行追記（JSON スキーマ検証あり） | 追記専用・上書き削除不可・1 行 4KB 上限・秘密語拒否 |
| `hub.memory_search` | read-only | `Memory MCP` ＋ `agent-hub/memory/` を横断検索 | Tier 2（PII）除外フィルタ適用 |
| `hub.memory_upsert` | write（監査付き） | Tier 1 技術・運用記憶を追加/更新し、監査ログへ同時記録 | `PC_BRIDGE_ALLOW_ACTIONS` 必須・Tier 2 キーワード拒否 |

## 段階的実行計画（Phase 0〜2）

### Phase 0: 止血と前提整理（最優先・ローカル DSH 実行）

- [ ] `~/.agents/mcp.json` の平文 Bearer と `dsh.env` の生トークン 2 行を `bws`（または `fnox + age`）へ
  退避し、`betterleaks` で 0 件を確認する。
- [ ] failed systemd user unit 4 件（`auto-update-user.service`, `repo-deps-update.service`,
  旧 Bitwarden, gpui-task-manager）と `dsh-health-report` 終了コード 1 の原因を確認・修復する。
- [ ] `~/.agents` の未コミット 35 件（Azure スキル 19 件・`.skill-lock.json`）・`~/.claude/skills`
  リンク切れ 10 本・`~/AGENTS.md` 二重注入・`opencode.log` ローテーションを整理する。
- [ ] 他セッションの機微情報除去に伴うローカル PC 全リポジトリの `git fetch --prune` / `pull --ff-only`
  （履歴書き換え分はクリーン確認後に `origin/<branch>` 同期）を完了する。
- [ ] 退役対象（Pi / Orca・Orca Bots）の常駐停止・不要ファイル退避、および Hermes の v1.0.0 更新または
  停止待機を確定する（T3 Code は `T3CODE_TELEMETRY_ENABLED=false` を設定）。

### Phase 1: PC ハブ基盤（Private リポ＋Rust 集約＋`pc-bridge-gw` 拡張）

- [ ] Private リポジトリ `Seduce0068/agent-hub` を作成し、`ledger/`・`state/`・`memory/`・
  `config-snapshots/` の初期構成と `betterleaks` pre-commit/CI ゲートを配置する。
- [ ] PC 側 Rust コレクタ（`hub-collect.rs` または Cargo バイナリ）を実装し、DSH 索引 JSON /
  OpenCode `opencode.db`（ro） / T3 `*.ndjson` / Antigravity `history.jsonl` /
  `muse-cli export-data` から日次で `ledger/YYYY-MM.jsonl` と `state/current.json` を生成する
  `systemd --user` タイマーを追加する。
- [ ] `pc-bridge-gw` に上記 4 ツール（`hub.get_state`, `hub.log_event`, `hub.memory_search`,
  `hub.memory_upsert`）を追加し、DSH・Gemini（`pc-cli` / `Pc Bridge Mcp`）・Muse（`Pc Gw`）から
  疎通検証する。

### Phase 2: 設定ドリフト自動化と運用定着

- [ ] `~/.agents/bin/check.rs` 系統を拡張し、Gemini カスタム指示・Muse `AGENTS.md`・
  `~/.config/opencode/AGENTS.md` のドリフト検査と出力生成を自動化する。
- [ ] 全ハーネス共通の運用スキル（`hub-sync/SKILL.md`）を `Seduce0068/agents/skills/` に追加し、
  「起動時 `hub.get_state` → 完了時 `hub.log_event`」を標準化する。
- [ ] Antigravity クオータ復活後に棚卸しを実施し、本ノートの Antigravity 欄とアダプタ仕様を追記する。

## ローカル DSH への引き継ぎ事項

- 本 PR のレビュー・承認・マージはクロスハーネス分離ルールに従いローカル DSH 側で実施すること。
- マージ後、まず Phase 0 の 4 チェック項目を安全側（読み取り確認→非破壊修正→検証）で消化し、
  完了後に Phase 1 の `agent-hub` 初期化と `pc-bridge-gw` ソース確認へ進むこと。

## Phase 0 実施結果（2026-12-11 DSH 実施）

読み取り確認 → 非破壊修正 → 検証の順で消化した。秘密値・実トークンは記載しない。

- 平文トークン: 完了。`~/.agents/mcp.json` の memory Bearer を `{env:MEMORY_TOKEN}` へ、
  `~/.config/opencode/dsh.env` の生トークン 2 行を削除した。`fnox + age` に
  RADEON/LOGFARE/MEMORY を追加し、dsh-web 2 ユニットは drop-in で `fnox exec` 経由へ切替え
  （daemon-reload 済み、次回再起動で有効）。`betterleaks` は両ファイル 0 件、
  systemd 一時ユニットで全 16 キーの注入と `dsh --version` を実測した。
- failed unit 4 件: 完了。`auto-update-user` は `npm outdated` の exit 1 を成功扱いへ、
  `repo-deps-update` は exact pin の `openrustbooks` を cargo update 対象外へ変更した
  （クリーン worktree の `cargo test` 7 件 pass）。Bitwarden/GPUI の transient は reset-failed。
  failed unit は 0 件。
- `dsh-health-report`: 一部完了。4 unit と条件未成立 timer（drkonqi）の WARN を解消した。
  残 WARN はディスク 85%（733G/915G）と Gemini weekly 2.9% の 2 件で、ユニットは
  `SuccessExitStatus=1` により success のまま。
- 設定ドリフト: 完了。`~/.agents` の未コミット 35 件を整理し、Azure 系 22 スキルを含む
  30 スキル・bin 3 本・lock/manifest を commit（`8ef944b`）。pre-push の betterleaks が
  `.betterleaks.toml` を読むよう修正。`~/.claude/skills` のリンク切れ 11 本を削除し、
  `opencode.log` に user logrotate + timer を追加した。
- AGENTS 二重注入: 変更なし。`~/AGENTS.md` は `~/.agents/AGENTS.md` への symlink 1 本で、
  DSH と opencode の読込は `~/.agents/AGENTS.md` の 1 回のみ。二重注入は再現しなかった
  （Pi 用に symlink は維持）。
- 全ローカルリポジトリ: 172 リポジトリに `fetch --prune` と ff-only pull を実行した。
  結果は更新 77・変更なし/対象外 82・未コミット skip 8・失敗 5（巨大参照リポ 2 の fetch timeout と
  履歴書き換え由来の diverged 3）。

### ハーネス退役と Hermes/T3 整理（2026-12-11 追記）

- **Pi 退役**: 実行プロセスなし。`~/.pi`（178MB）と `~/.local/bin/pi` symlink を
  `~/.local/share/retired/20261211/pi/` へ退避した。スキル・ルーティングへの影響なし。
- **Orca（Orca Bots）退役**: AppImage 版の app / daemon / pty scope を停止し、
  `~/.config/orca`（260MB）・`~/.cache/orca`（765MB）・`~/.orca`（Bots, 180KB）・
  AppImage・`orca-ide` symlink を `~/.local/share/retired/20261211/orca/` へ退避した。
  `orca-cli` / `orchestration` スキルは `~/.agents/archive/skills/` へ移し、
  `~/.claude/skills` と `~/.gemini/config/skills` の symlink を削除（`65f82ea`）。
  なお `/usr/bin/orca` は GNOME の画面読み上げであり退役対象外。
- **Hermes**: 導入済み v1.0.2 が v1.0.0 以上で更新不要。`hermes pause` を実行し、
  cron / kanban / gateway の新規ターンを停止した（`~/.hermes/ESTOP`、予約ジョブ 0 件）。
  再開は `hermes resume`。
- **T3 Code**: `T3CODE_TELEMETRY_ENABLED=false` を `~/.config/environment.d/90-t3code.conf`
  と systemd user 環境に設定した。実行中インスタンスは再起動後に反映される。
- **再検証**: failed unit 0、平文トークン 0（`mcp.json` / `dsh.env`）、`~/.agents` 未コミット 0、
  agents / Policy の CI は green。全リポジトリ同期の再実行結果は末尾に追記する。

### Phase 0 の残課題（Phase 1 以降）

- 平文の残存: `~/.dsh/cordis.patch.yml` の memory Bearer、`~/.dsh/.env` の 15 キー、
  `~/.config/opencode/secrets/*.key`。mcpfs の token 解決を含めて fnox/age へ寄せる。
- `~/.config/opencode` の未コミット 17 件（plugins 2・scripts 14・todo.md）の整理。
- `set-provider-keys.rs` が `dsh.env` / `~/.dsh/.env` を再生成する経路を fnox 書き込みへ変更。
- `references/frameworks/tauri/docs`・`work/openrustbooks`・`work/houritsu` は ahead/behind の
  diverged。force 相当は行わず、履歴書き換え後の同期方針を決めてから処理する。
- ディスク使用率と Gemini 週次クォータは環境要因で、health-report の WARN が残る。
- `~/.local/share/retired/20261211/`（約 1.5GB）は猶予後に削除判断（削除は承認必須）。
- T3 の実行中インスタンス再起動でテレメトリ停止を反映する。

- 再同期（23:32 開始）: 更新 12・変更なし/対象外 148・未コミット skip 8・失敗 4
  （`chromium-docs` の fetch timeout と diverged 3）。

## Phase 1 実施結果（2026-12-12 DSH）

読み取り確認 → 非破壊修正 → 検証の順で実施した。秘密値・Tier 2 は扱っていない。

- **pc-bridge-mcp の独立化**: 実測では `pc-bridge-mcp.service` は既に `active (running)` で、
  PID の親は `systemd --user`、cgroup は `app.slice/pc-bridge-mcp.service` だった。
  DSH / OpenCode / mcp.json に pc-bridge の子プロセス起動設定はなく、DSH 非依存は既に成立していた。
  `Restart=always`・`After/Wants=network-online.target`・`enabled` を確認し、サービス再起動後も
  `pc.system_status`（`pc-cli status`）が応答することを実測した。
- **Private リポジトリ**: `Seduce0068/agent-hub` を Private で作成し、`main` へ初期構築を push した
  （`06e8acc`、以降のスナップショット更新は `b2cfc82`）。README に Tier 0/1/2 の境界とスキーマ、
  `ledger/2026-12.jsonl`・`state/current.json`・`state/context.md`・`memory/` を配置し、
  betterleaks と Rust ゲートの GitHub Actions を追加した。ローカル `betterleaks` は 0 件。
- **Rust コレクタ**: `agent-hub/collector` に `hub-collect` を実装した。DSH / OpenCode / T3 の
  データ量・最新更新・バージョン、`systemd --user` の failed unit と timer、主要 4 リポの
  branch/dirty/ahead/behind を読み取り専用で収集し、絶対パス・ホスト名・メール・秘密値を
  出力前に拒否する。`cargo test` 9 件 pass、`cargo clippy -D warnings` と `cargo fmt --check` は 0。
  `hub-collect.timer`（毎日 05:10）を enable し、手動実行で `state/` と `ledger/` の更新を確認した。
- **hub 4 ツール**: `pc-bridge-mcp` に `hub.get_state` / `hub.memory_search`（読み取り）と
  `hub.log_event` / `hub.memory_upsert`（`PC_BRIDGE_ALLOW_ACTIONS` 必須）を実装した。
  秘密値・PII・絶対パス・トラバーサル・サイズ超過を拒否する。`cargo test` 13 件 pass、
  clippy 0。サービスを再起動し、MCP 経由で読み取り 2 ツールの応答と、ゲート無効時の
  書き込みツール非公開（`tool not allowed`）を実測した。
- **未完了（ブロッカー）**: pc-bridge-mcp のローカル repo には remote がなく、
  `Seduce0068/pc-bridge-mcp` も存在しないため PR を作成できなかった。変更はローカルの
  feature ブランチ `feat/hub-tools-20261212`（`8b8d022`）に保持している。公開先の決定が必要。
- **CI ブロッカー**: `agent-hub` の GitHub Actions は、アカウントの支払い失敗または
  支出上限によりジョブが起動しなかった（check-run annotation: "recent account payments have
  failed or your spending limit needs to be increased"）。ローカル検証は完了済みで、
  課金設定の解消後に再実行が必要。
- **再確認した残課題**: 夜間タイマーで `auto-update-user`（failures=15）・`repo-deps-update`
  （openrustbooks。修正はソースのみでバイナリ未再ビルド）・`dsh-plugin-update` が再度 failed。
  ディスク使用率は 87%。

## Phase 1 仕上げと夜間タイマー修復（2026-12-12 DSH）

- **pc-bridge-mcp の Private リポ化**: betterleaks（git 全履歴 + src/README/Cargo）0 件を確認し、
  Private `Seduce0068/pc-bridge-mcp` を作成した。`main`（`b6beecf`）と
  `feat/hub-tools-20261212`（`8b8d022`）を push し PR #1 を作成（自己マージなし）。
  [PR #1](https://github.com/Seduce0068/pc-bridge-mcp/pull/1)
- **agent-hub のローカルゲート化**: GitHub Actions を `workflow_dispatch` のみに変更し、
  `.githooks/pre-push` + `scripts/local-gate.sh` で betterleaks / cargo fmt / clippy / test を
  必須化した（`core.hooksPath=.githooks`、commit `2d7d24d`）。push 時にゲートが通り、
  dispatch 化後は Actions ジョブが起動しないことを確認した。
- **OpenCode の pc-bridge 登録**: `opencode.jsonc` は秘密を含むため `3b41cf8` で追跡解除済みで、
  設定そのものは PR にできない。ローカルでは `opencode mcp add pc-bridge --url
  http://127.0.0.1:8088/mcp --header 'x-bridge-token={file:...}' --global` を実行し、
  `opencode mcp list` で `pc-bridge connected`（tools=12）を確認した。再現手順は README へ
  追記して PR #2 を作成（自己マージなし）。
  [PR #2](https://github.com/Seduce0068/grobalOpencodeSettings/pull/2)
- **dsh-plugin-update**: `dsh-remote@1.6.8` が dsh 0.2.3-alpha.3 と非互換で検証失敗していた。
  更新後に旧版（1.6.7）へ戻すピン処理を追加し、手動実行で
  `pin dsh-remote=1.6.7 ... update verified` を確認した。修正は PR #3（自己マージなし）。
  [PR #3](https://github.com/Seduce0068/grobalOpencodeSettings/pull/3)
- **repo-deps-update**: バイナリをソースから再ビルド（旧版は `.bak-20261212` に退避）し、
  `--only openrustbooks --apply` が rc=0（up to date）で完了した。ユニットは reset-failed。
- **auto-update-user**: `npm outdated` から DSH 内部パッケージを全除外するよう修正し、
  手動実行とサービス実行の両方で failures=0（旧 failures=15）を確認した。
- **failed unit**: 3 件とも reset-failed 後に `systemctl --user --failed` は 0 件。
- **ディスク（読み取り専用）**: df は 751G/915G（87%）。ホーム 592G の内訳は
  ドキュメント 148G・document 102G・.local 55G・.cache 34G・downloads 25G・.config 24G。
  Rust の `target/` 合計は約 302GiB（最大は jarvis/rust 55.8G、OpenCodeRust 51.8G）。
  削除候補の目安は target 群（再生成可能）、`.cache` 34G、repo-deps-auto 11.8G、
  retired 1.5G、downloads 25G。今回は削除していない。

## Phase 2（Hub 疎通開通・Memory 鮮度回復・軽微改善）（2026-12-12 DSH）

- **同期**: マージ済み PR を反映し、`pc-bridge-mcp` を `main`（`3fa9c39`）、
  `~/.config/opencode` を `master`（`50af245`）へ `pull --ff-only` した。
- **pc-bridge-gw**: allowlist は `scripts/deploy-pc-bridge-gw.sh` / `.rs` の
  `ALLOWED_TOOLS` にあり、`hub.get_state` / `hub.memory_search` を追加して再デプロイした
  （`success:true`）。ゲートウェイ経由の `/cli/tools` に 2 ツールが出現し、
  `hub.get_state` は HTTP 200 / `ok:true`、`hub.log_event` は HTTP 403 のまま。
  PR #2（自己マージなし）: [passkey-gateway PR #2](https://github.com/Seduce0068/passkey-gateway/pull/2)
- **Memory MCP**: 稼働確認は `memory-mcp.serpent.pp.ua/mcp`（Cloudflare Worker + Durable Object）。
  更新前は 8 entities / 7 relations。Tier 1 のみ（確定ハーネス布陣、`agent-hub`、
  `pc-bridge-mcp`、`memory-mcp-meta`）を追加し、**12 entities / 11 relations** へ更新した。
  鮮度は `memory-mcp-meta` の `last_updated: 2026-12-12T12:24:45+09:00`。
- **hub-collect**: `state/current.json` に `memory_mcp`（`reachable` / `entities` / `relations` /
  `last_updated` / `checked_at`）を追加。`memory-mcp-meta` を読み取り専用で参照する
  （トークンは `~/.dsh/.env` から読み、curl 設定は stdin で argv に出さない）。
  `./scripts/local-gate.sh` は betterleaks 0・fmt/clippy 0・test 11 件 pass で、
  commit `8101578` を push 済み。実測値は entities 12 / relations 11 /
  last_updated `2026-12-12T12:24:45+09:00`。
- **pc-bridge-mcp 軽微改善**: `looks_like_email` は TLD が英字 2 文字以上のときだけ
  メールと判定し、`pkg@1.6.8` / `pkg@2.0.0-rc.1` の誤検知を解消した。
  `valid_ts` は `Z` と `-HH:MM` を許容。テスト 15 件 pass・clippy 0 を確認し、
  PR #2（自己マージなし）: [pc-bridge-mcp PR #2](https://github.com/Seduce0068/pc-bridge-mcp/pull/2)
  テスト通過済みのため release を再ビルドし、`pc-bridge-mcp.service` を再起動した。
  ローカル MCP は 12 tools・`hub.get_state` 200、ゲートウェイ経由も 200 を再確認。

## Gemini PR レビュー・秘密移行・diverged 解消（2026-12-12 DSH）

- **Gemini 作成 PR 6 件**: 差分と CI を確認し、すべてマージした（自己マージなし）。
  - `Seduce0068/agents#13`（Hub 読み取りツールと `memory-mcp-meta` 規約）
  - `Seduce0068/muse-hub#7`（`pc-cli hub-state` / `hub-search`）
  - `Seduce0068/workflows#4`（security-gates 再利用ワークフロー）
  - `Seduce0068/policy-guard#7`（fail-closed git hooks と PR テンプレート）
  - `Seduce0068/dsh-config#2`（repo hygiene 監査・週次 timer）
  - `Seduce0068/Policy_discussion_casualconversation#13`（Git hygiene P0 レビュー。
    `notes/index.md` / `notes/log.md` のコンフリクトを master 取り込みで解消し、
    okf-validate / markdownlint / betterleaks 通過後にマージ）
- **検証**: `bin/check-routes.rs --agents-home ~/.agents --gemini-md ~/.gemini/GEMINI.md` は
  BUDGET / ROUTES 34/34 / GEMINI 18 links すべて OK。`pc-cli hub-state 2` と
  `pc-cli hub-search hub 2` も応答を確認。
- **平文秘密の移行**: `~/.dsh/.env` の 15 キーは fnox(age) に揃え、不足していた
  `CLOUDFLARE_API_TOKEN` / `OPENCODE_CONSOLE_TOKEN` / `OPENCODE_GO_API_KEY` を追加した。
  `.env` は秘密を含まない 0600 のスタブへ置換し、`~/.dsh` が Git 管理外であることを確認。
  `cordis.patch.yml` の Bearer 2 箇所は、opencode_console を
  `process.env.OPENCODE_CONSOLE_TOKEN` 参照へ、memory（disabled）はヘッダーを削除した。
  `fnox exec -- dsh --profile web --dump-config` は rc=0、両ファイルの betterleaks は 0 件。
  memory トークンを fnox から取得する `mcpfs-mount` 修正は PR #4:
  [grobalOpencodeSettings PR #4](https://github.com/Seduce0068/grobalOpencodeSettings/pull/4)
- **diverged 3 リポジトリ**:
  - `work/gpui-task-manager`（ahead 260 / behind 274）: ローカル独自パッチ 13 件を確認したため、
    変更せず `backup/diverged-20261212` ブランチを切って退避した。
  - `work/houritsu`（ahead 23487 / behind 23535）: ローカル独自のコミット件名 0 件
    （履歴書き換えによる分岐）と確認し、`origin/main`（`6d77aa0`）へ揃えた。
  - `work/openrustbooks`（ahead 11 / behind 12）: `git cherry` の独自パッチ 0 件を確認し、
    `origin/master`（`5aeb77a`）へ揃えた。
