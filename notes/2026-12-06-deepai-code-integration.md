---
type: Note
title: "DeepAI Code の設定構造と DSH・opencode 連携"
description: "~/.deepai-code 配下の実測調査。acp プロファイルの調整、AGENTS.md の探索仕様、他ハーネスのアダプタ構成"
tags:
  - deepai
  - dsh
  - acp
  - harness-integration
generated:
  by: dsh
  at: "2026-12-06T19:55:00+09:00"
status: "approved"
---

## 背景

DeepAI Code（GUI）が DSH と opencode を内部に取り込んでいることが分かり、
設定の所在と acp プロファイルの扱いを実測した。`~/.config/deepai-code-v2/` は
Chromium のキャッシュにすぎず、実体は `~/.deepai-code/` にある。

## 設定ディレクトリの構造

| パス | 役割 |
| --- | --- |
| `bin/deepai` | CLI ラッパー。`T3CODE_HOME` と `T3CODE_CLI_PATH` を設定する |
| `userdata/client-settings.json` | UI 設定 67 キー。フォント・差分表示・通知など |
| `userdata/deepai/dsh/` | **DSH 連携設定**（DeepAI Code が生成） |
| `userdata/deepai/opencode/opencode.json` | **opencode 設定**。`enabled_providers: ["deepai"]` |
| `caches/*.json` | 他エージェントのアダプタ状態（antigravity / claudeAgent / codex / cursor） |
| `userdata/secrets/*.bin` | 暗号化された秘密。平文ではない |

## acp プロファイルの実測

起動コマンド:

```bash
node ~/.npm-global/bin/dsh --profile acp
```

`DSH_HOME=~/.dsh-agentrouter` が設定され、設定は
`~/.dsh-agentrouter/cordis.patch.yml`（555 行）から読まれる。
`~/.deepai-code/userdata/deepai/dsh/deepai.patch.yml` は `--patch` で
渡されていないため**使われていない**。

### dsh-base が既にロードしているもの

`--dump-config` で確認した結果、`tool-subagent` / `tool-goal` / `plan-mode` /
`agent-team` はいずれも `dsh-base` 由来で**ロード済み**だった。
`cordis.patch.yml` の「コメントを外して有効化」というテンプレートは
旧版（`spawn_teammate` 時代）のもので、外すと壊れる。

### acp で落とすべきもの

ACP（Agent Client Protocol）は `commands` / `modes` / `plans` をサポートしない。
そのため次の 2 つはクライアントから制御できないまま自動継続し、
`session/prompt` が返らなくなる。

| 機能 | 問題 |
| --- | --- |
| `tool-goal` + `goal-round-driver` | 自動継続が最大 256 ラウンド続き、クライアントがタイムアウトする。`paused` からの `resume` も仕様で拒否される |
| `plan-mode` | モード切替も承認チャンネルも無いままプロンプトだけ残る |

### 適用した設定

`~/.dsh-agentrouter/profiles/acp/cordis.patch.yml`:

```yaml
- id: tool-goal
  disabled: true

- id: goal-round-driver
  disabled: true

- id: plan-mode
  disabled: true
  config: {}

- id: tool-subagent
  config:
    provider: spawn
    toolName: subagent
    maxDepth: 1
    maxActiveSubagents: 4

- id: tool-subagent-control
  config:
    interrupt: true
```

### 落とし穴: config を持つエントリは config も書く

`config` を持つエントリに `disabled: true` だけを書いても効かない。
`config: {}` を併記して初めて無効化される。`tool-goal` は `config` を
持たないため `disabled: true` だけで効いたが、`plan-mode` は
`config`（`section`）を持つため効かなかった。

### allowedAgentPresets は設定しない

acp プロファイルには `agent-preset-registry` が無く、`standard` preset も
定義されていない。指定すると起動時に例外で落ちる。また `dsh-scope` は
親のツールを子へ継承するため、`arch-reviewer` 等を使っても読み取り専用には
ならない（ペルソナ指示のみ）。

## 検証結果

```text
$ DSH_HOME=~/.dsh-agentrouter dsh --profile acp --dump-config
exit=0

tool-goal: disabled
goal-round-driver: disabled
plan-mode: disabled
tool-subagent: enabled (maxDepth: 1, maxActiveSubagents: 4)
tool-subagent-control: enabled (interrupt: true)
```

## DeepAI Code の AGENTS.md 探索

`app.asar` を解析した結果、次のパターンを読み込んでいた。

```javascript
he8 = new Set(["AGENTS.md", "CLAUDE.md", "CLAUDE.local.md"])
q = [".cursor/rules/**/*.mdc", "AGENTS.md", "CLAUDE.md", "CLAUDE.local.md",
     ".cursorrules", ".cursorignore"]
```

`loadRulesFromDirAndAncestors` という関数があり、**プロジェクトのルートから
祖先ディレクトリへ遡って** `AGENTS.md` を探す。複数見つかった場合は
パスをキーにした Map で重複を排除する。

### 未確認

- 祖先探索の上限（ホームまで遡るか、ルートまでか）
- `~/.agents/AGENTS.md` をホーム直下に置いた場合に読まれるか

グローバル配置の専用パス（`~/.deepai-code/AGENTS.md` 等）は見つからなかった。

## 他ハーネス・アダプタ

| アダプタ | 状態 |
| --- | --- |
| `antigravity` | `enabled: false` / `installed: false` |
| `claudeAgent` | 設定ファイルあり（16,853 B） |
| `codex` | 設定ファイルあり（879 B） |
| `cursor` | `enabled: false` |

`caches/*.json` は DeepAI Code が生成するキャッシュであり、手で書き換えても
GUI 操作で上書きされる。有効化は GUI の設定画面から行う。

## 学び

- 設定の所在は `~/.config/<app>/` とは限らない。Electron アプリでも
  `~/.<app>/` を使うものがある。両方を確認する。
- 「設定ファイルが無い」と結論する前に、ホーム直下のドットディレクトリまで見る。
- `--dump-config` があれば、設定ファイルの推測より実測を優先する。
