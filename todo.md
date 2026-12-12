---
type: Todo
title: "Policy_discussion_casualconversation プロジェクトTODO"
description: "Policy_discussion_casualconversation 固有のタスクを管理するプロジェクト内 TODO。複数プロジェクト横断のタスクはグローバルTODOへ置く。"
tags:
  - todo
  - policy-discussion
  - tasks
generated:
  by: dsh (lead)
  at: "2026-11-17T20:08:58+09:00"
status: draft
---

## 進行中

（項目なし）

## 未着手

- [ ] gpui-task-manager の backup/diverged-20261212（独自 13 パッチ）の扱いを決定
- [ ] `~/.config/opencode/secrets/*.key` と set-provider-keys.rs の fnox 移行

- [ ] Memory MCP の `memory-mcp-meta` を更新する規約を各ハーネスへ周知（鮮度の維持）
- [ ] pc-bridge-gw / pc-bridge-mcp の Phase 2 PR を別ハーネスでレビュー・マージ

- [ ] agent-hub の GitHub Actions 有効化（支払い失敗/支出上限の解消待ち）
- [ ] OpenCode の MCP 登録を版管理するか方針決定（`opencode.jsonc` は追跡外）

- [ ] agent-hub の GitHub Actions を有効化（アカウントの支払い失敗/支出上限の解消待ち）

- [ ] マルチハーネス Phase 0 残課題（2026-12-11 DSH 実施分）
  - [x] 平文: `~/.dsh/cordis.patch.yml` の Bearer 2 箇所と `~/.dsh/.env` の 15 キーを
    fnox(age) へ移行（`.env` は 0600 スタブ、mcpfs は PR #4 で fnox 参照）。
    残: `~/.config/opencode/secrets/*.key` と `set-provider-keys.rs` の再生成経路。
  - `~/.config/opencode` の未コミット 17 件（plugins 2・scripts 14・todo.md）を整理。
  - `set-provider-keys.rs` が `dsh.env` / `~/.dsh/.env` を再生成する経路を fnox 書き込みへ変更。
  - ディスクは 2026-12-12 の target 整理で 52% まで低下（残 WARN は Gemini 週次クォータのみ）。

- [ ] ハーネス設計 15 本の統合タスク（2026-12-05 棚卸し完了に基づく）
  - 完了: 棚卸し Note `notes/2026-12-05-harness-docs-consolidation.md`。
    重複 P1〜P10、検証済み不整合 V2〜V10、採用候補 9 件、保留 6 件。
    e76dc43 / ac2ba4a を push 済み。
  - 次の 3 タスク: (1) 保証レベル 5 段の共通定義文書の作成と 15 本の差し替え、
    (2) auto-mechanic O2/M2・family F4・feasibility 未確認節の修正（V8 / V9 / V10）、
    (3) オーケストレーター比較試験（親 / Gemini Task + Neon / Claude）。
    検証方法は棚卸し Note の「次に実行する 3 タスクと検証方法」を参照。
- [ ] **code ホストの認可境界が app と同じ**（同一 OIDC クライアント・同一 allowed-users・IdP セッション共用のため、app に入れる人は pairing コード 5 分だけで
      opencode＝ホスト実行面へ到達できる）。code 専用クライアントと allowed-users の分離が必要 — 根拠 `trial/compose.trial.yaml:28,63,92` / R3-DE02 /
      confirmed
- [ ] `system-all-update-boot.service` が 2026-11-22 の起動時に失敗したまま（最終再起動が 11-22 のため現在も同一起動内）。`sudo system-all-update`
      の再実行で解消できるか確認が必要 — 2026-12-02
- [ ] oauth2-proxy の OIDC discovery を loopback 化する案（`--skip-oidc-discovery` + JWKS を
      127.0.0.1）は**ブラウザでのログイン確認ができるまで保留**（トンネル断でもゲートを起動できる利点がある） — 2026-12-02

### 優先度: 中

- [ ] **保留（外部制約）**: CI 基盤が無く、selftest も絶対パス・外部ツリー・生きたサービス依存 — 根拠 `scripts/selftest.sh:4,16` / R3-TQ08 / confirmed
- [ ] `__Host-` Cookie 接頭辞の**ブラウザ確認待ち**（要件充足は実測済みだが、夜間に未検証の認証変更を残さないため安定状態へ戻した。試すときは `scripts/try-host-cookie.sh
      apply` → ログイン確認 → 失敗なら同 `revert`） — 2026-12-02

## 完了

- [x] 2026-12-12: Gemini 作成 PR 6 件（agents#13, muse-hub#7, workflows#4,
  policy-guard#7, dsh-config#2, Policy#13）をレビュー・CI 確認のうえマージ
- [x] 2026-12-12: agents の check-routes（ROUTES 34/34・GEMINI 18 links）と pc-cli hub-state/hub-search を検証
- [x] 2026-12-12: diverged 3 リポを解消（houritsu・openrustbooks は origin へ、
  gpui-task-manager は backup/diverged-20261212 へ退避）
- [x] 2026-12-12: pc-bridge-mcp を main の c4862c7 へ同期（PR #2 マージ反映）
- [x] 2026-12-12: Rust target 45 件を cargo clean（除外 6 リポジトリ）し、
  pnpm/uv/pip/npm の標準キャッシュを整理。ディスク 87% → 52%（約 304GiB 解放）
- [x] Phase 2: pc-bridge-gw の allowlist に hub 読み取り 2 ツールを追加・デプロイし、
  gateway 経由 200 と書き込み 403 を確認（[PR #2](https://github.com/Seduce0068/passkey-gateway/pull/2)）
- [x] Phase 2: Memory MCP を 8 entities / 7 relations から 12 / 11 へ更新し、
  Tier 1 布陣と hub 構成を反映（last_updated 2026-12-12T12:24:45+09:00）
- [x] Phase 2: hub-collect に Memory MCP 鮮度（memory_mcp）を追加し local-gate 通過、
  commit 8101578 を push
- [x] Phase 2: pc-bridge-mcp の email/Timestamp 検証を修正しテスト 15 件 pass、
  [PR #2](https://github.com/Seduce0068/pc-bridge-mcp/pull/2) 作成・再ビルド/再起動
- [x] Phase 2: pc-bridge-mcp（main）と ~/.config/opencode（master）を同期
- [x] Phase 1 仕上げ: Private `Seduce0068/pc-bridge-mcp` 作成と PR #1
  [PR #1](https://github.com/Seduce0068/pc-bridge-mcp/pull/1)（自己マージなし）
- [x] agent-hub: Actions を workflow_dispatch 化し pre-push ローカルゲートを追加（2d7d24d）
- [x] OpenCode: pc-bridge をローカル登録し connected/tools=12 を確認、手順 PR #2
  [PR #2](https://github.com/Seduce0068/grobalOpencodeSettings/pull/2)
- [x] dsh-plugin-update: dsh-remote 1.6.8 非互換を 1.6.7 ピンで修復し手動検証、PR #3
  [PR #3](https://github.com/Seduce0068/grobalOpencodeSettings/pull/3)
- [x] 夜間タイマー: repo-deps 再ビルド（openrustbooks rc=0）、auto-update failures=0、
  failed unit 3 件を reset-failed して 0 件を確認（2026-12-12）
- [x] Phase 1: pc-bridge-mcp の DSH 非依存を実測し、再起動後も pc.system_status 応答を確認（2026-12-12）
- [x] Phase 1: Private `Seduce0068/agent-hub` の初期構築、Rust コレクタ、hub-collect.timer を導入（2026-12-12）
- [x] Phase 1: pc-bridge-gw に hub 4 ツールを実装（テスト 13 件・clippy 0、PR #1）（2026-12-12）
- [x] Pi / Orca（Orca Bots）退役、Hermes 停止待機、T3 テレメトリ停止（2026-12-11）
  - 退避先: `~/.local/share/retired/20261211/`。Orca スキルは `~/.agents/archive/skills/`（65f82ea）。
  - Hermes は `hermes pause`、T3 は `T3CODE_TELEMETRY_ENABLED=false` を environment.d に設定。

- 完了済みタスク 215 件は [アーカイブ](notes/2026-12-05-todo-archive.md) へ退避した。

## メモ

- プロジェクト固有のタスクはこのファイルに追記する。複数プロジェクト横断のタスクはグローバルTODO（`~/.config/opencode/todo.md`）へ置く。
- 2026-11-29 の残課題抽出（swarm-project-review + swarm-todo-discovery / R1 6 体、cross-skill 集約）で 36 件を追記。
- 2026-11-29 swarm-coding（完全無制限プロファイル）で 36 件を対応。フォーク v1.0.20 をリリースし、プロファイルへ反映。npm test は 872 件すべて通過。
- 実行を見送った項目（client.js 分割、notify/host.js の inject 集約・モジュール分割）は設計判断として ADR に記録した。低リスクで副作用の大きいリファクタを同時に入れない判断。
- AdGuard の 5 分タイマー案は watchdog 検知遅延を招くため 30 秒に復元した。
- トークンファイルは 0600、gitignore に `trial/caddy/dsh-token.txt` を追加済み。
- 2026-11-30 の swarm-coding（R1 8 体 / R2 4 体 / R3 3 体 / R4 3 体）で
  移行容易化の設計を確定。`harness/opencode/` のみ実在、check-config.sh は
  `tools/` 配下という R4 の指摘を反映済み。上流 PR・force push・外部送信は未実施。
