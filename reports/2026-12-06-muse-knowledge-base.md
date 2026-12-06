---
type: Report
title: "Muse を使い倒す基盤の構築結果"
description: "X リンク 96 件の分類、muse-hub の作成、Muse 自身による選定と、そこから判明した事項"
tags:
  - muse
  - knowledge-base
  - x-knowledge
  - agy
generated:
  by: dsh
  at: "2026-12-06T18:15:00+09:00"
status: "approved"
---

## 概要

X に散らばっていたリンク 96 件を分類し、Muse が `github` コネクタ経由で読める
`muse-hub`（Private）に台帳として置いた。分類は agy（`gemini-4-neon-high`）、
一次情報の取得と検証は DSH が担当した。

Muse に台帳を読ませたところ、**こちら側の誤りを 1 件指摘された**（後述）。

## 1. X リンクの分類（agy に委譲）

96 件を 4 分割し、並列で agy に投げた。

| 分類 | 件数 | 意味 |
| --- | --- | --- |
| `tool` | 16 | GitHub リポジトリ、CLI、SDK。即導入候補 |
| `knowhow` | 47 | プロンプト、ワークフロー、設計論 |
| `case` | 14 | 実践報告、ベンチマーク |
| `skip` | 19 | 宣伝・雑談。除外 |

収集元は `notes/2026-12-05-session-link-inventory.md`（120 件中の unique 96 件）。

## 2. `muse-hub` の作成

`https://github.com/Seduce0068/muse-hub`（**Private**）

| パス | 内容 |
| --- | --- |
| `index.md` | 入口。構成と読み方 |
| `x-knowledge/records.jsonl` | 96 件の機械可読レコード |
| `x-knowledge/classified.raw.txt` | 分類の生データ |
| `x-knowledge/tool-candidates.md` | tool から抽出した GitHub 7 件の一次情報 |

**Muse の `github` コネクタは既に接続済み**（53 / 164 の connector が connected）。
`muse-cli send` でリポジトリを指定すると実際に読めることを実測で確認した。

## 3. tool 16 件から抽出した GitHub 7 件

FxTwitter API で投稿本文を取得し、`gh api` で実測値を取った。

| リポジトリ | ★ | ライセンス | 判定 |
| --- | --- | --- | --- |
| `mvanhorn/last30days-skill` | 81,188 | MIT | 使える |
| `ClickHouse/ClickHouse` | 51,391 | Apache-2.0 | 使える |
| `duckdb/duckdb` | 43,784 | MIT | 使える |
| `EricJujianZou/rederive` | 2,291 | MIT | 使える |
| `openai/mcpfs` | 2,075 | Apache-2.0 | 既に導入済み |
| `ryogrid/deepwiki-with-muse` | 1 | **なし** | 参照のみ |
| `ryogrid/JomoDB_Zeta` | 1 | MIT | 用途不明 |

## 4. Muse 自身による選定（実測）

`muse-cli session-start --title "AIナレッジ整理"` で専用スレッド
（`1d673b34-0aca-4294-9d02-0a5f44ec590e`）を作り、`muse-hub` を読ませた。

### Muse が選んだ 3 件

| リポジトリ | Muse の理由 |
| --- | --- |
| `last30days-skill` | 出典付きの調査。Muse の裏取り用途に直接合う |
| `rederive` | 逆質問で設計を再導出。`cross-review` の補完 |
| `duckdb` | `records.jsonl` の集計に使える。サーバー不要 |

### Muse が除外した 4 件

| リポジトリ | Muse の理由 |
| --- | --- |
| `ClickHouse` | サーバー型は運用コストが高い。DuckDB で足りる |
| `openai/mcpfs` | 既に稼働中。新規導入ではない |
| `deepwiki-with-muse` | ライセンスなしで導入不可 |
| `JomoDB_Zeta` | 説明が空で用途不明 |

## 5. Muse が指摘した誤り

**`last30days-skill` の「API キー不要」は部分的に誤り。**

Muse の指摘:

```text
READMEではReddit・HN・Polymarket・GitHubは即利用可だが、X・YouTube・TikTokなどは
キーやブラウザセッションが必要とされている。最初はキー不要の範囲で使う。
```

こちらは X の投稿本文（「APIキーなしで動く」）をそのまま台帳に書いていた。
**一次情報の README まで読んでいなかった。** Muse が正しい。

## 6. MuseAI-Skills の正体

**リンク集ではない。** 実測した構成は次のとおり。

| 要素 | 実測 |
| --- | --- |
| `opt/hatch/skills/` | **68 件**の `SKILL.md` |
| `opt/hatch-image/bin/` | Node.js / npm / bwrap の実行環境 |
| コードファイル | **114 件** |
| ライセンス | **なし** |

**Muse / Hatch の内蔵スキル群と実行環境の非公式スナップショット。**
Muse の VM 内にもともとあるものなので、Muse に再投入する意味はない。

### 扱い

| 用途 | 可否 |
| --- | --- |
| Muse の能力境界の確認 | 可 |
| プロンプト最適化の参考 | 可 |
| 設計パターンの着想 | 可 |
| 原文コピー・再配布 | 不可 |
| `~/.agents/skills` への流用 | 不可 |

## 7. 未着手

| 項目 | 理由 |
| --- | --- |
| `knowhow` 47 件 / `case` 14 件の一次情報取得 | tool 16 件を優先した |
| `x-ingest`（新着リンクの自動取り込み） | 別タスク。`rust-script` で作る予定 |
| Muse の TypeScript Space 作成 | Muse 側の UI 操作が必要 |

## 参照

- `https://github.com/Seduce0068/muse-hub`（Private）
- `~/.dsh/tool-catalog.md`（Muse 5 件の measuring 記録）
- `notes/2026-12-05-session-link-inventory.md`（元のリンク集）
