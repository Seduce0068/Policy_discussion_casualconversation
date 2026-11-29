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

### 優先度: 高

（項目なし）

### 優先度: 中

- [ ] `~/.agents/bin/check.sh` に hooks 参照先・skill-lock `skillPath`・references 導線の 3 ゲートを追加 — 2026-11-30（提案版を `/tmp` で検証済み、共通正本への適用は承認待ち）
- [ ] 共有正本の未 push コミット `7ce4f77` を origin/master へ反映（要ユーザー承認: 外部送信） — 2026-11-30

### 優先度: 低

（項目なし）

## 完了

- [x] fork の README 3 言語と配布元 URL を 1.0.20 / <account> に統一 — 2026-11-29
- [x] README / USAGE に fork 固有の挙動を追記 — 2026-11-29
- [x] DSH 起動トークンの抽出を journal 依存から脱却し fail-closed 提案を ADR に記録 — 2026-11-29
- [x] 平文トークンの永続化を見直し（0600 + gitignore + ADR） — 2026-11-29
- [x] Sec-Fetch-Site 上書きを PWA cold launch の 2 箇所に限定 — 2026-11-29
- [x] adguard-https-bypass の QUIC 未除外を意図的判断として文書化 — 2026-11-29
- [x] client.js 分割は設計判断として ADR/提案に記録（実行は見送り） — 2026-11-29
- [x] host/client の globalThis 契約を ADR に文書化 — 2026-11-29
- [x] fork 固有のリリース先・バージョンを config に外出し — 2026-11-29
- [x] npm test の 2 件失敗を解消（872 件すべて通過） — 2026-11-29
- [x] v1.0.10〜v1.0.20 のリリースノートを追加 — 2026-11-29
- [x] PROBES のロケール網羅性を全観点で揃える — 2026-11-29
- [x] notify/host.js の readJsonBody で不正 JSON・過大ボディに 400 を返す — 2026-11-29
- [x] plugin.test.mjs の到達不能な t.skip を削除 — 2026-11-29
- [x] package.json の file: / link: 絶対パスを相対パス化 — 2026-11-29
- [x] バージョン文字列を package.json version に一本化 — 2026-11-29
- [x] update 確認値（checkedRelease）を nonce 化 — 2026-11-29
- [x] notify/host.js の依存取得を ADR 提案に記録（集約は見送り） — 2026-11-29
- [x] VAPID / 暗号化 / ストア / ルート分割を ADR 提案に記録 — 2026-11-29
- [x] copy.js の new Function 動的評価を JSON 読込に置き換え — 2026-11-29
- [x] watchdog の healthy() を期待ステータスで判定 — 2026-11-29
- [x] backup-offsite.sh に set -e を追加 — 2026-11-29
- [x] 古い .bak/.preserve スクリプトを docs/archive へ移動 — 2026-11-29
- [x] AdGuard bypass タイマーを 30 秒に維持（5 分案は取り下げ） — 2026-11-29
- [x] @publicPwa のバイパスを静的アセット拡張子に限定 — 2026-11-29
- [x] /gate-done を内部ヘッダで識別する正式パスとして ADR 化 — 2026-11-29
- [x] cordis.patch.yml の disabled 古エントリに理由と再有効化条件を明記 — 2026-11-29
- [x] notify/host.js の 7 日 cutoff を設定可能化 — 2026-11-29
- [x] sw.js の response.clone() を typeof ガードに揃える — 2026-11-29
- [x] normalizeConfig の appleStatusBarStyle を trim する — 2026-11-29
- [x] cache-bump コメントをバージョン明記に整理 — 2026-11-29
- [x] ACK 待機を notifyConfig.ackGraceMs で設定可能化 — 2026-11-29
- [x] device-mode 判定の契約をテストで固定 — 2026-11-29
- [x] watchdog.log を世代ローテーションに変更 — 2026-11-29
- [x] oauth2-proxy agent の auth/request ログを無効化 — 2026-11-29
- [x] Cookie SameSite の非対称を ADR に記録 — 2026-11-29
- [x] 既存の draft レポート 4 件を検証し index / log とコミット — 2026-11-30
- [x] Harness 移行容易化 R2 設計レポートを追加（swarm-coding 完全無制限プロファイル） — 2026-11-30
- [x] dsh-config-export の再現性ギャップを文書化し check-config.sh に --restored を追加 — 2026-11-30
- [x] 新興ハーネス検出結果と dsh-config-manager の試用境界をレポートへ追補 — 2026-11-30
- [x] Qoder / ZCode / Antigravity の一次情報を確認し移行レポートへ反映 — 2026-11-30
- [x] ローディング UX 設定改善を GUI・設定ファイルで検証（該当キーなし、適用不可と判定） — 2026-11-30
- [x] `dsh-config-manager` の読み取り系コマンドを実機試用し結果を記録 — 2026-11-30
- [x] 先描画ハックの副作用レビューを読み取り専用で実施（修正は上流 PR のため承認要） — 2026-11-30
- [x] dsh / opencode / cursor / antigravity / qoder / zcode / deepai の import 可能性を dry-run で実測 — 2026-11-30
- [x] `dsh-config-manager` の export/import を隔離環境で検証し、generator 委譲の可否を確定 — 2026-11-30（ランタイム分区の GUI export は手動で残る）
- [x] 配布リポジトリのプレースホルダ一覧と CI 構文チェックを補強 — 2026-11-30
- [x] todo-discovery で新規バックログ 6 件を発掘しレポートへ記録 — 2026-11-30
- [x] 上流 cursor の実装状況を確認（0.2.3-alpha.3 に既実装、PR 不要と判定） — 2026-11-30
- [x] ハーネス移行容易化の設計決定を ADR-003 として記録 — 2026-11-30
- [x] 移行 runbook に MCP 解決レイヤとプロバイダ再計算手順を追記 — 2026-11-30
- [x] DSH / opencode の通知イベント対応表を作成（値はプレースホルダのみ） — 2026-11-30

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
