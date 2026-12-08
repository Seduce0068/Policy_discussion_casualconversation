---
type: Note
title: "DSH 引き継ぎ: Kubuntu PC・Android 最適化スキルの同期と初回診断実行"
description: "Seduce0068/agents に追加した device-optimizer スキルをローカル同期し、Kubuntu PC と Galaxy の Phase 1 読み取り専用診断を実行する手順"
tags:
  - dsh-handoff
  - kubuntu
  - android
  - adb
  - optimization
  - skill
generated:
  by: "gemini"
  at: "2026-12-08T16:25:00+09:00"
status: "draft"
---

## 目的

X 投稿 3 本（Windows PC 最適化 2 種・Android ADB 最適化 1 種）を Kubuntu（KDE Plasma）＋
`dsh` / `antigravity` CLI＋Galaxy（ADB）向けに移植した再利用スキル `device-optimizer` を
ローカル環境へ同期し、安全ガード付きで初回診断（Phase 1）を実行する。

## Gemini 側で完了済みの項目

- `Seduce0068/agents` に `skills/device-optimizer/SKILL.md` を追加（PR マージ済み）。
  - `pc-quick`（Kubuntu 簡易・安全版）
  - `pc-full`（Kubuntu 徹底 3-Phase 版・Bash 3 点セット生成）
  - `android`（PC から ADB 経由で Galaxy を非 root 診断・最適化）
- 自作常駐（`dsh`、`mcpfs-mount.service`、`passkey-gateway` 等）、SSH 鍵、`gh` 認証、
  `~/.agents`、連携アプリ（Termux・KDE Connect・Home Assistant 等）の保護ルールを組み込み済み。

## 実行ルール

- Phase 1 は**必ず読み取り専用**で実行し、提案一覧を出してユーザー承認を得るまで設定を変更しない。
- Phase 2 へ進む場合は、先に `~/pcopt-backup/<YYYYMMDD-HHMMSS>/` へ退避と
  復元スクリプト（`rollback-pcopt.sh` / `rollback-android.sh`）を作成し、`bash -n` を通す。
- ネットワーク設定変更は疎通・遅延チェック付きの自動ロールバックガードを必須とする。
- 秘密情報やトークン類はログやバックアップへ出力しない。

## タスク一覧

### Task 1: ローカル `~/.agents` の同期

```bash
git -C ~/.agents pull --ff-only
```

`~/.agents/skills/device-optimizer/SKILL.md` が取得できたことを確認する。

### Task 2: Kubuntu PC の Phase 1 診断を実行

`device-optimizer` スキルを読み込み、まずは `pc-full`（手早く済ませたい場合は `pc-quick`）で
Phase 1（読み取り専用診断）を実行する。

- 出力内容: 環境サマリー、体感ボトルネック TOP 5、プラン S / A / B の提案一覧。
- 提案一覧を出した時点で停止し、ユーザーの選択・承認を待つ。

### Task 3: Android（Galaxy）の Phase 1 診断を実行（任意）

USB デバッグまたはワイヤレスデバッグ（`adb connect <ip>:<port>`）で接続したうえで、
`device-optimizer` スキルの `android` モードで Phase 1（読み取り専用診断）を実行する。

- 最初に `adb devices -l` で対象シリアルを確認する。
- 診断結果と改善案（期待効果・リスク・復元コマンド）を出して承認待ちで停止する。
- 作業完了後は USB / ワイヤレスデバッグの無効化を案内する。

## 参照元

- Windows PC 最適化（簡易版）: `https://x.com/studio_yebisu/status/2129865272408604831`
- Windows PC 最適化（詳細版）: `https://x.com/studio_yebisu/status/2129865275583713410`
- Android ADB 最適化: `https://x.com/momotomo1/status/2129908471579713804`
