---
type: Playbook
title: "DSH 引き継ぎ: 全リポジトリ監査の残作業・CI 復旧手順"
description: "Seduce0068 全 31 リポジトリ監査で検出した CI 失敗・ブランチ残留・設定整理をローカル DSH で完了させる実行プロンプト"
tags:
  - dsh-handoff
  - github
  - ci
  - rust
  - repository-audit
generated:
  by: "gemini"
  at: "2026-12-06T17:51:00+09:00"
status: "draft"
---

## 目的

2026-12-06 の全 31 リポジトリ監査で検出した課題のうち、Gemini 側で未完了のローカル作業
（`cargo fmt`、CI 失敗の再現・修正、残留ブランチ整理、Private リポの Actions 消費削減）を
ローカル DSH で順次解消する。

## Gemini 側で完了済みの項目

- 全オリジナル 25 リポジトリで `deleteBranchOnMerge: true` を有効化済み。
- 空 Wiki を確認した 7 リポジトリ（`bitwarden-gpui-poc`, `Seduce0068`, `kaibunshoHokanko`,
  `dsh-gitbash-win`, `cordis-rs`, `dsh-gpui-client-poc`, `rag-poc`）の Wiki を無効化済み。
- `Seduce0068/openrustbooks` の説明文の文字化け（`リダー` → `リーダー`）を修正済み。
- ワークフロー修正 PR 3 件を作成済み。
  - `Seduce0068/jarvis#1`: `apt_packages` のインラインコメント削除（exit code 123 修正）
  - `Seduce0068/workflows#1`: `setup-go` へ `cache: false` 追加（`go.mod` 不在警告解消）
  - `Seduce0068/knowledge#1`: `components` の文字列化とジョブ `permissions` 明示

## 実行ルール

- 変更は原則ブランチを切って PR で提出し、CI 通過を確認してからマージする。
- 秘密情報・ローカル絶対パスをコミットしない。
- `Seduce0068/workflows#1` マージ後に `v1` タグを付け替える場合は、
  `jarvis/.github/workflows/ci.yml` 内の `check-workflow-pins` 記録 SHA も更新する。
- 課金・Billing 設定変更やリポジトリのリネーム・削除・Archive 化はユーザー確認後に実施する。

## タスク一覧（優先順）

### Task 1: 作成済み PR 3 件の CI 確認とマージ判断

```bash
gh pr checks 1 -R Seduce0068/jarvis
gh pr checks 1 -R Seduce0068/workflows
gh pr view 1 -R Seduce0068/knowledge
```

- `jarvis#1` と `workflows#1` の CI が green ならマージする。
- `knowledge#1` は Private リポの Actions 課金枠復旧後に CI を確認してマージする。

### Task 2: `cargo fmt` 失敗 3 リポジトリの即時復旧

対象: `KubuntuStrageCleanRustscript`, `system-diagnostics`, `gpui-file-explorer`

- 各リポで `cargo fmt --all` を実行し、`cargo fmt --all -- --check` が通ることを確認して PR 作成。
- `gpui-file-explorer` は `app/supply-chain/config.toml` 不在で `cargo vet` がスキップされているため、
  `cargo vet init` するか不要ならワークフローから外すかを検討する。

### Task 3: Public リポジトリの CI 失敗 6 件の原因特定と修正

| リポジトリ | 失敗ステップ | 主な確認ポイント |
| --- | --- | --- |
| `bitwarden-gpui-poc` | `型チェック（check）` (exit 101) | コンパイルエラー修正、Open PR #8 (`gpui-kit 0.12.0`) の追従可否 |
| `gpui-task-manager` | `cargo audit` / `cargo-deny` (exit 1) | 脆弱性・ライセンス・重複依存の解消、Open PR #6/#7 処理 |
| `openIllustration` | `追加ゲート` (exit 1) | ローカルで `extra_gates` を再現して修正 |
| `openrustbooks` | `追加ゲート` (exit 1) | ローカルで `extra_gates` を再現して修正 |
| `cordis-rs` | `追加ゲート` (exit 1) | ローカルで `extra_gates` を再現して修正 |
| `userscript` | `Run tests` (exit 1) | テスト失敗箇所の修正、個人メモ・ツール設定の分離検討 |

失敗ログ確認コマンド:

```bash
for r in bitwarden-gpui-poc openIllustration gpui-task-manager openrustbooks userscript cordis-rs; do
  echo "=== $r ==="
  RID=$(gh run list -R "Seduce0068/$r" --limit 5 --json databaseId,conclusion \
    -q '[.[] | select(.conclusion=="failure")][0].databaseId')
  [ -n "$RID" ] && gh run view "$RID" -R "Seduce0068/$r" --log-failed | tail -n 30
done
```

### Task 4: 残留ブランチ・大容量・ツール設定の整理

- `gpui-task-manager`: 11 ブランチ（`archive/master`, `master`, `round31-safe`,
  `swarm/main-latest` 等）のマージ状態を確認し、不要ブランチを削除候補として一覧化。
  リポジトリ容量 25.4MB の原因も `git rev-list --objects --all` 等で確認する。
- `jarvis`: `integrate/markdownlint` ブランチの要否確認。
- 複数リポにコミット済みのツール固有ディレクトリ（`.serena`, `.obsidian`, `.opencode`,
  `.cursor`, `.amazonq`）は、共有不要なものを `.gitignore` へ移行する PR を検討。
- `openclaw-workspace`（Public）へ `README.md` と `.gitignore` を追加し、
  状態ファイル（`openclaw-workspace-state.json`）の公開妥当性を確認する。

### Task 5: Private リポジトリの Actions 消費分数削減（枠復旧と並行）

- 対象 7 リポ: `grobalOpencodeSettings`, `agents`, `passkey-gateway`,
  `Policy_discussion_casualconversation`, `dsh-config`, `dsh-gitbash-win`, `rag-poc`
- ユーザーによる GitHub Billing / spending limit 確認と並行し、`push` 毎の全履歴スキャンや
  重いジョブを `pull_request` / `workflow_dispatch` / `paths:` 限定へ見直して消費分数を抑える。

## 完了条件

- [ ] `jarvis#1` / `workflows#1` の CI 通過・マージ結果が記録されている。
- [ ] `fmt` 失敗 3 リポの修正 PR が作成またはマージされている。
- [ ] Public リポ 6 件の CI 失敗原因が特定され、修正 PR または Issue が起票されている。
- [ ] 不要ブランチ・Archive 候補（`kaibunshoHokanko` 等）・リネーム候補の判断材料が揃っている。
