---
type: Note
title: "dsh の opencode-go-responses カタログ実態（ビルトイン欠落と reasoningEfforts 宣言）"
description: "dsh 0.2.3-alpha.3 で opencode-go-responses がビルトインに無いこと、実効 opencode-go の全置換、主要モデルの reasoningEfforts 宣言状況を設定確認だけで整理する"
tags:
  - dsh
  - dsh-config
  - model-catalog
generated:
  by: "dsh-agent"
  at: "2026-12-12T19:58:00+09:00"
status: "draft"
---

## 目的

[PR #3](https://github.com/Seduce0068/dsh-config/pull/3) の `models:` 全置換による副作用と、
`beam-free` / `subq-savant-1.4-free` の `reasoningEfforts` 宣言状況を確認する。
モデル実行は行わず、`~/.dsh/cordis.patch.yml` と `dsh --profile web --dump-default-config` の
設定確認だけによる（1 ターン検証はしていない）。

## 確認結果

### opencode-go-responses はビルトインに存在しない

`dsh 0.2.3-alpha.3` の既定設定には `opencode-go` だけがあり、`opencode-go-responses` の
プロバイダ定義は無い。よって PR #3 の `models:` 全置換で失われる
ビルトインの `opencode-go-responses` モデルは存在しない。

### 実効 opencode-go カタログは user patch が全置換している

`~/.dsh/cordis.patch.yml` の `opencode-go` は `models:` を全置換するため、実効カタログは
`beam-contributor` / `deepseek-v4.1-flash` / `hy4-flash` の 3 モデルだけになる。
ビルトインには `beam-free`、`claude-haiku-5-5`、`minimax-m3` などもあるが実効カタログには出ない。
`models:` を全置換する設定である以上、追加・削除は user patch 側で明示管理する必要がある。

### reasoningEfforts の宣言状況

実効カタログ（2026-12-12 時点）の宣言を照合した。

| モデル | プロバイダ | reasoningEfforts |
| --- | --- | --- |
| `muse-ember-1.1-free` | opencode-go-responses | `low` / `medium` / `high` / `max` |
| `subq-savant-1.4-free` | opencode-go-responses | なし（既定値のみ） |
| `iceman-contributor-free` | opencode-go-responses | なし（既定値のみ） |
| `beam-contributor` | opencode-go | なし（既定値のみ） |
| `deepseek-v4.1-flash` | opencode-go | なし（ビルトインには `off` / `low` / `high` / `max`） |
| `beam-free` | なし（ビルトイン定義のみ） | なし |

宣言があるのは `muse-ember-1.1-free` だけである。`reasoningEffort` を明示指定する場合は、
モデル定義への `reasoningEfforts` 宣言が必要になる
（[エフォート A/B 実測](../reports/2026-12-12-effort-ab-eval.md) 参照）。

## 注意

- モデルの応答品質・エフォート伝達は検証していない。必要になった時点で 1 ターン実測する。
- `~/.dsh/cordis.patch.yml` は `~/.agents/bin/agents-sync.rs` が生成するため直接編集しない。
