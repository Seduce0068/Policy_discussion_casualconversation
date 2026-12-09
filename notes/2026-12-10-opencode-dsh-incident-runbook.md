---
type: Note
title: "OpenCode Desktop 起動エラーと dsh モデルプロバイダ消失の復旧記録"
description: "2026-12-10 に発生した OpenCode 2.4.5 のポート競合・pkexec 127 不具合および dsh llm-pi-ai 設定検証エラーの原因・復旧・再発防止を記録する"
tags:
  - opencode
  - dsh
  - troubleshooting
  - runbook
  - dsh-handoff
generated:
  by: "gemini"
  at: "2026-12-10T01:20:00+09:00"
status: "draft"
---

## 概要

2026-12-10 に Kubuntu ローカル環境で同時期に発生した 2 件の障害について、
実測ログに基づく原因・復旧手順・ローカル `dsh` で実施すべき再発防止タスクを記録する。

1. **OpenCode Desktop 2.4.5**: ポート `49374` 競合による起動失敗および `pkexec` 終了コード `127`。
2. **`dsh` (`dsh-web-agentrouter.service`)**: `llm-pi-ai` の設定検証エラーによる全モデルプロバイダ非表示。

## 事象 1: dsh のモデルプロバイダ全消失

### 原因（実測ログで確認済み）

`~/.dsh/cordis.patch.yml` の `llm-pi-ai` 行へ `opencode-go-responses` のモデル
`muse-ember-1.1-free` を追加した際、`input` 配列へ MIME タイプ文字列を記述した。

```json
"input": [
  "text",
  "image/jpeg",
  "image/png",
  "image/gif",
  "image/webp",
  "video/mp4",
  "application/pdf"
]
```

`@deepseek-ai/dsh-llm-pi-ai` のスキーマ検証では `input` に `"text" | "image"` のみ許可されるため、
以下の `ValidationError` で `llm-pi-ai` プラグイン全体の起動がスキップされ、
UI 上で全モデルプロバイダが消失したように見えた（定義および `~/.dsh/.credentials.yaml` は無傷）。

```text
dsh: warning: 1 entry did not activate
llm-pi-ai (@deepseek-ai/dsh-llm-pi-ai): ValidationError: invalid config:
  - $.providers.opencode-go-responses.models[1].input[1] expected "text" | "image" but got "image/jpeg"
```

### 実施済み復旧

- `~/.dsh/cordis.patch.yml` の該当 `input` を `["text","image"]` へ修正。
- `systemctl --user restart dsh-web-agentrouter.service` を実行し、
  `ValidationError` / `did not activate` なしで正常起動することを確認。

### 教訓・注意点

- `cordis.patch.yml` には Cordis 独自タグ `!!js` が含まれるため、
  標準の Python `yaml.safe_load` では構文チェック時に `tag:yaml.org,2002:js` で失敗する。
- 設定変更後は必ず `journalctl --user -u dsh-web-agentrouter.service --since "-1min"` で
  `did not activate` や `ValidationError` の有無を確認する。

## 事象 2: OpenCode Desktop 2.4.5 の起動失敗と pkexec 127

### 原因（実測＋一次 Issue で確認済み）

| 症状 | 原因 | 根拠 |
| --- | --- | --- |
| `Managed service port 49374 on 127.0.0.1 is already in use` | 既存の `/usr/local/bin/opencode serve --hostname 127.0.0.1 --port 49374` がポートを占有。`opencode service stop` は対象外プロセスに対し終了コード `0` を返し停止しなかった | [anomalyco/opencode#54267](https://github.com/anomalyco/opencode/issues/54267) |
| `Error: Command pkexec exited with code 127` | `.deb` 版の `/opt/OpenCode/chrome-sandbox` が `0755`（setuid なし）で配布されており、Chromium が `PR_SET_NO_NEW_PRIVS` を有効化するため `pkexec` が権限昇格に失敗する | [anomalyco/opencode#58157](https://github.com/anomalyco/opencode/issues/58157) |

### 実施済み復旧と回避策

- `ss -tlnp | grep 49374` で占有 PID を特定し `kill <PID>` したが、別 PID で自動再起動した。
  systemd 等の常駐ユニットが `opencode serve --port 49374` を維持している可能性が高く、
  常駐サービスを維持する場合は `opencode service set port <別ポート>` で Desktop 側を分離する。
- `pkexec` 127 回避策（必要時）: `sudo chmod 4755 /opt/OpenCode/chrome-sandbox` を付与するか、
  アプリ内アップデートを使わず公式 `.deb` を手動インストールする
  （`.deb` 更新時に再度 `0755` へ戻る可能性があるため注意）。

## ローカル dsh 向け残タスク（再発防止）

1. **モデル追加・設定変更時の自動検証を強化**:
   `~/.dsh/cordis.patch.yml` の `llm-pi-ai` 行にある各モデルの `input` 配列が
   `"text"` / `"image"` のみであることを確認する検証ロジックを、
   既存の `dsh-config-audit` または設定更新スクリプトへ組み込む。
2. **Memory MCP への知見同期**:
   本ノートの 2 件の知見（`llm-pi-ai` の `input` enum 制約、OpenCode の `49374` 残留・`chrome-sandbox` 0755）を
   ローカル Memory MCP へ登録する。
3. **不要バックアップの整理（任意）**:
   復旧確認後、`~/.dsh/cordis.patch.yml.bak-pre-input-fix-20261210` 等の
   一時バックアップを運用方針に合わせて整理する。

## 対応状況（2026-12-10 追記）

残タスクへの対応結果を記録する。

1. **input 配列検証**: `passkey-gateway/scripts/config-audit.sh` の
   「AI ハーネス（MCP）」セクションへ検証を追加した（commit `c249141f`）。
   llm-pi-ai 行を JSON として解析し、全モデルの `input` が
   `"text"` / `"image"` のみであることを確認する。
   実測では `models=400 with_input=384 bad=0` で、負例
   （`image/jpeg` を再混入）でも検出できることを確認した。
2. **Memory MCP への知見同期**: 本ノートの2知見を Mnemon Document
   （ID `1ea751eb-be0f-4fad-b0f1-a53dd311ebaf`）へ登録した。
3. **ポート分離**: `opencode.service`（systemd、enabled）の MainPID `92215` が
   `127.0.0.1:49374` を保持していることを確認した。
   Desktop の managed service は `~/.config/opencode/service.json` で
   `port=49375` に固定されており、Desktop 2.5.0 がそのポートで起動中である。
   追加の変更は不要だった。
   `/opt/OpenCode/chrome-sandbox` は引き続き `0755` だが、Desktop は起動中のため、
   必要になった場合のみ `chmod 4755` を検討する。
