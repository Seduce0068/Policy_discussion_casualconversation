---
type: Playbook
title: "DSH 引き継ぎ: 全 25 個人リポジトリ重点レビューとハーネス横展開基盤の整備（完全版）"
description: "openrustbooks を含む全 25 個人リポジトリ実測レビュー結果と、身近な人向けハーネス横展開（Core + ドメイン別オーバーレイ）を見据えた改善実行計画"
tags:
  - dsh-handoff
  - code-review
  - harness
  - refactoring
  - ssot
generated:
  by: "gemini"
  at: "2026-12-06T18:36:00+09:00"
status: "draft"
---

## 目的

2026-12-06 に実施した全 25 個人リポジトリ（`openrustbooks` 含む・Fork 6 件は棚卸し対象）の
実コード重点レビューで特定した構造課題と、身近な人の属性・環境向けハーネス横展開
（例: 個人英語塾向けハーネス等、`Core + オーバーレイ` 構造）を見据えた基盤整備を、
ローカル DSH で優先順に実行する。

## Gemini 側で作成済みの PR（要 CI 確認・マージ判断）

```bash
gh pr checks 1 -R Seduce0068/jarvis
gh pr checks 1 -R Seduce0068/workflows
gh pr checks 1 -R Seduce0068/openrustbooks
gh pr view 1 -R Seduce0068/knowledge
```

- `Seduce0068/jarvis#1`: `apt_packages` インラインコメント削除（CI exit 123 修正）
- `Seduce0068/workflows#1`: `setup-go` へ `cache: false` 追加（マージ後 `v1` タグ更新時は
  `jarvis` の `check-workflow-pins` 記録 SHA も同期）
- `Seduce0068/openrustbooks#1`: `web-sys` 重複 feature 削除、`rumdl` 依存 1 本化＋検査スクリプト整合、
  `todo.md` 完了 201 件の `docs/todo-archive.md` 退避
- `Seduce0068/knowledge#1`: `rust-toolchain` の `components` 文字列化と `permissions` 明示
  （Private リポの Actions 枠復旧後に CI 確認）

## 横断の優先タスク

### Priority 1: ハーネス横展開に向けた Core / オーバーレイ分離と SSOT 化

`notes/2026-12-05-harness-docs-consolidation.md` で確認された設計文書 15 本のドリフト
（保証レベル 5 段・データ分類・承認ゲートの逐語反復と矛盾 V2〜V10）と同じ構造が、
実装リポジトリ側でも起き始めているため先に解消する。

- **`agents` / `dsh-config` / `grobalOpencodeSettings` の責務分離**:
  - `agents` を「ハーネス非依存・ドメイン共通 Core」の唯一の正本とする。
  - `opencode-environment-report/scripts/report.rs` が `agents/skills/` と
    `dsh-config/instructions/skills/` に重複コピーされている状態を解消し、同期または参照へ一本化する。
  - 身近な人向け（例: 個人英語塾 `english`、家族 `family` 等）の差分は
    「Core 参照 + 薄いオーバーレイ（語彙・データ分類差分・承認ゲート差分・環境差分）」として
    テンプレート化できる構造へ寄せる。
- **Windows / 非エンジニア導入基盤の整備**:
  - `dsh-gitbash-win`（Windows 環境向け）と `passkey-gateway`（認証・外部公開ゲート）は
    横展開時の導入窓口になるため、テスト補強（特に `passkey-gateway` の Caddy/認証回帰）と
    最小セットアップ手順の整備を優先する。
- **設計文書 15 本の統合着手**:
  - `2026-12-05-harness-docs-consolidation.md` の結論どおり、保証レベル 5 段・データ分類・
    共通承認ゲートを 1 つの Core 定義へ括り出し、検証済み不整合 V2〜V10 を解消する。

### Priority 2: `todo.md` の一括アーカイブ化（コンテキスト削減・即効性高）

`openrustbooks` は PR #1 で退避済み。残る完了 50 件超の 9 リポも `docs/todo-archive.md` へ退避する。

| リポジトリ | 完了 / 未着手 | 方針 |
| --- | --- | --- |
| `gpui-file-explorer` | 1,202 / 0 | 全完了を退避し、真の残課題のみ残す |
| `jarvis` | 840 / 29 | 完了 840 件を退避、未着手 29 件を優先度整理 |
| `cordis-rs` | 375 / 12 | 完了 375 件を退避 |
| `openIllustration` | 315 / 14 | 完了 315 件を退避 |
| `rag-poc` | 262 / 0 | 完了 262 件を退避 |
| `bitwarden-gpui-poc` | 173 / 5 | 完了 173 件を退避 |
| `dsh-gpui-client-poc` | 103 / 8 | 完了 103 件を退避 |
| `gpui-task-manager` | 63 / 0 | 完了 63 件を退避 |
| `grobalOpencodeSettings` | 50 / 11 | 完了 50 件を退避 |

### Priority 3: 安全性・依存・`openrustbooks` 個別残課題の是正

- **`openrustbooks`**:
  - 直近 CI の `extra_gates` 失敗（exit 1）をローカル再現して修正する。
  - `desktop/src/lib.rs` と `desktop/src/main.rs` を分離し、`desktop/Cargo.toml` の
    パッケージ全体 `[lints.rust] dead_code = "allow"` を撤廃する。
  - `web/Cargo.toml`（未使用候補 38 個）および `core/Cargo.toml` の `web-sys` feature を
    `cargo check --target wasm32-unknown-unknown` で検証しつつ削減し、ルート `Cargo.toml` の
    `tokio = { features = ["full"] }` 継承を見直す。
  - `scripts/verify-gpui.sh`（`rustc >= 1.100`）を `paths: ['gpui/**', 'core/**']` の別ワークフローで CI 配線。
  - 91KB の `README.md` と `GOAL.md` の完了記録 26 セクションを整理する。
- **`gpui-file-explorer`**:
  - `win32/src/lib.rs` の Win32 FFI `unsafe` ブロック 8 箇所
    （L158, 179, 228, 247, 295, 318, 328, 367）へ `// SAFETY:` コメントを補完する。
- **`tokio = { features = ["full"] }` の最小化**:
  - `jarvis`, `system-diagnostics`, `dsh-gpui-client-poc`, `openrustbooks` で不要な `tokio` feature を絞る。
- **ツール固有ディレクトリの `.gitignore` 移行**:
  - `.serena` / `.obsidian` / `.opencode` / `.cursor` / `.amazonq` がコミットされている 10 リポ
    （`openrustbooks`, `grobalOpencodeSettings`, `passkey-gateway`,
    `Policy_discussion_casualconversation`, `openIllustration`, `KubuntuStrageCleanRustscript`,
    `userscript`, `system_all_update`, `jarvis`, `system-diagnostics`）で共有不要なものを除外する。

### Priority 4: 巨大単一ファイルの段階分割（保守性・ビルド時間改善）

1. `gpui-file-explorer`: `app/src/main.rs`（23,210 行）、`app/src/settings.rs`（7,188 行）、
   `app/src/settings_ui.rs`（4,915 行）
2. `openIllustration`: `server/src/tests.rs`（21,745 行）、`client/src/lib.rs`（7,377 行）、
   `server/src/lib.rs`（7,013 行）
3. `agents`: `skills/yomiyasu/scripts/yomiyasu_diff.py`（12,497 行）
4. `cordis-rs`: `tests/core_services.rs`（7,940 行）
5. `openrustbooks`: `web/src/lib.rs`（7,404 行）、`desktop/src/commands/config.rs`（2,458 行）
6. `bitwarden-gpui-poc`: `src/cache_tests.rs`（6,247 行）、`src/auth_tests.rs`（5,809 行）
7. `jarvis`: `rust/jarvis-context/src/builder.rs`（4,897 行）、
   `rust/jarvis-policy/src/approval.rs`（4,717 行）
8. `userscript`: `openFilter.js`（3,955 行）
9. `gpui-task-manager`: `web/src/shell.rs`（3,622 行）
10. `rag-poc`: `ragcore/src/main.rs`（2,984 行）

### Priority 5: テスト薄層リポの補強と整理候補

- **テスト追加対象**:
  - `Policy_discussion_casualconversation`（Rust スクリプト 1,232 行 / 0 テスト）
  - `knowledge`（Rust スクリプト 885 行 / 0 テスト）
  - `grobalOpencodeSettings`（4,166 行 / 8 テスト）
  - `passkey-gateway`（8,679 行 / 32 テスト）
  - `howdy-notifier`（85 行 / 1 テスト、異常系を数件追加）
- **整理・Archive 候補（要ユーザー最終確認）**:
  - `kaibunshoHokanko`（2023 年学習用・96 行）→ Archive 候補
  - `openclaw-workspace`（Public・README/.gitignore 不在）→ 導線追加または Private 化検討
  - `Seduce0068`（プロフィール README 1.5KB）→ 主要公開リポ導線の拡充
  - Fork 6 件（`deepseek-harness`, `opencode`, `UserScripts`, `OpenCodeRust`, `ZenzaWatch`,
    `dsh-mobile-maxxing`）→ 独自パッチ不在のものは削除・Archive 検討

## 検証コマンド

```bash
# 例: gpui-file-explorer の unsafe / fmt / clippy 確認
cd ~/projects/gpui-file-explorer 2>/dev/null || true
cargo clippy --workspace --all-targets -- -D warnings -D clippy::undocumented_unsafe_blocks
```

## 完了条件

- [ ] 作成済み PR 4 件（`jarvis#1`, `workflows#1`, `openrustbooks#1`, `knowledge#1`）の CI 確認・処理が完了。
- [ ] `agents` / `dsh-config` 間の重複スキルが解消され、横展開向け Core + オーバーレイ境界が明文化されている。
- [ ] 完了 50 件超の大型 9 リポで `todo.md` アーカイブ PR が作成されている。
- [ ] `openrustbooks` の `desktop` `dead_code` 撤廃・`gpui-file-explorer` の `SAFETY` 8 箇所補完が完了。
- [ ] 上位リポ（`gpui-file-explorer`, `openIllustration`, `openrustbooks`, `jarvis`）の分割計画または PR が着手。
