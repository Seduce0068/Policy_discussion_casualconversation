---
type: Playbook
title: "DSH 引き継ぎ: 全 24 個人リポジトリ重点レビューとハーネス横展開基盤の整備"
description: "全 24 個人リポジトリ実測レビュー結果と、身近な人向けハーネス横展開（Core + ドメイン別オーバーレイ）を見据えた SSOT・肥大化・品質改善の実行計画"
tags:
  - dsh-handoff
  - code-review
  - harness
  - refactoring
  - ssot
generated:
  by: "gemini"
  at: "2026-12-06T18:31:00+09:00"
status: "draft"
---

## 目的

2026-12-06 の全 24 個人リポジトリ実測レビューで特定した構造課題と、
身近な人の属性・環境向けハーネス横展開（例: 個人英語塾向けハーネス等、`Core + オーバーレイ` 構造）
を見据えた基盤整備を、ローカル DSH で優先順に実行する。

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

完了済み項目が 50 件以上滞留している大型リポから、完了項目を `docs/todo-archive.md` へ退避する。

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

### Priority 3: 安全性・依存・ツール設定の是正

- **`gpui-file-explorer`**: `win32/src/lib.rs` の Win32 FFI `unsafe` ブロック 8 箇所
  （L158, 179, 228, 247, 295, 318, 328, 367）へ `// SAFETY:` コメントを補完し、
  `clippy::undocumented_unsafe_blocks` 準拠にする。
- **`tokio = { features = ["full"] }` の最小化**:
  `jarvis`, `system-diagnostics`, `dsh-gpui-client-poc` で不要な `tokio` feature を絞り、
  コンパイル時間・依存ツリーを削減する。
- **ツール固有ディレクトリの `.gitignore` 移行**:
  `.serena` / `.obsidian` / `.opencode` / `.cursor` / `.amazonq` がコミットされている 9 リポ
  （`grobalOpencodeSettings`, `passkey-gateway`, `Policy_discussion_casualconversation`,
  `openIllustration`, `KubuntuStrageCleanRustscript`, `userscript`, `system_all_update`,
  `jarvis`, `system-diagnostics`）で共有不要なものを除外する。

### Priority 4: 巨大単一ファイルの段階分割（保守性・ビルド時間改善）

1. `gpui-file-explorer`: `app/src/main.rs`（23,210 行）、`app/src/settings.rs`（7,188 行）、
   `app/src/settings_ui.rs`（4,915 行）
2. `openIllustration`: `server/src/tests.rs`（21,745 行）、`client/src/lib.rs`（7,377 行）、
   `server/src/lib.rs`（7,013 行）
3. `agents`: `skills/yomiyasu/scripts/yomiyasu_diff.py`（12,497 行）
4. `cordis-rs`: `tests/core_services.rs`（7,940 行）
5. `bitwarden-gpui-poc`: `src/cache_tests.rs`（6,247 行）、`src/auth_tests.rs`（5,809 行）
6. `jarvis`: `rust/jarvis-context/src/builder.rs`（4,897 行）、
   `rust/jarvis-policy/src/approval.rs`（4,717 行）
7. `userscript`: `openFilter.js`（3,955 行）
8. `gpui-task-manager`: `web/src/shell.rs`（3,622 行）
9. `rag-poc`: `ragcore/src/main.rs`（2,984 行）

### Priority 5: テスト薄層リポの補強と整理候補

- **テスト追加対象**:
  - `Policy_discussion_casualconversation`（Rust スクリプト 1,232 行 / 0 テスト）
  - `knowledge`（Rust スクリプト 885 行 / 0 テスト）
  - `grobalOpencodeSettings`（4,166 行 / 8 テスト）
  - `passkey-gateway`（8,679 行 / 32 テスト）
- **整理・Archive 候補（要ユーザー最終確認）**:
  - `kaibunshoHokanko`（2023 年学習用・96 行）→ Archive 候補
  - `openclaw-workspace`（Public・README/.gitignore 不在）→ 導線追加または Private 化検討
  - `Seduce0068`（プロフィール README 1.5KB）→ 主要公開リポ導線の拡充

## 検証コマンド

```bash
# 例: gpui-file-explorer の unsafe / fmt / clippy 確認
cd ~/projects/gpui-file-explorer 2>/dev/null || true
cargo clippy --workspace --all-targets -- -D warnings -D clippy::undocumented_unsafe_blocks
```

## 完了条件

- [ ] `agents` / `dsh-config` 間の重複スキルが解消され、横展開向け Core + オーバーレイ境界が明文化されている。
- [ ] 完了 50 件超の大型リポで `todo.md` アーカイブ PR が作成されている。
- [ ] `gpui-file-explorer/win32/src/lib.rs` の `unsafe` 8 箇所に `SAFETY` コメントが追加されている。
- [ ] 上位 3 リポ（`gpui-file-explorer`, `openIllustration`, `jarvis`）のモジュール分割計画または PR が着手されている。
