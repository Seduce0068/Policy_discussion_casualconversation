---
type: Reference
title: "Policy_discussion_casualconversation"
description: "政策検討メモと雑談記録を蓄積する個人ナレッジリポジトリの概要と運用手順"
tags:
  - policy
  - notes
  - okf
generated:
  by: opencode
  at: "2026-10-19T12:17:46+09:00"
status: "approved"
---

## 目的

- 政策・技術・社会課題などの検討メモを `notes/` に蓄積する。
- 雑談の中で得た気づきや話題を `chats/` に記録する。
- すべての文書を Open Knowledge Format (OKF) のフロントマターで管理し、
  検索と再利用に耐える形に保つ。

## 職場・チームでの転用を検討される方へ（AI 抽出用ガイド）

このリポジトリのツール本体をそのまま職場へ導入する必要はありません。
職場で利用許可されている AI（Copilot / ChatGPT / Gemini 等）に下のプロンプトを
そのまま貼り付けると、設計思想や運用ルールなど転用可能な知見だけを抜き出せます。

```text
以下の GitHub リポジトリ（特に `README.md`、`index.md`、`log.md`、`adr/`、`notes/`、`reports/` およびリポジトリ全体）を読み込み、一般の職場環境でも転用できる知見だけを日本語で抽出してください。

【抽出の条件】
- 個人環境固有の設定（特定 OS、独自 CLI、ローカルツール本体）は除外すること
- セキュリティ承認なしで今日から真似できる「運用ルール・ドキュメント構造・チェックリスト・設計判断」を優先すること
- 推測とリポジトリ内の明示記述を分けて示すこと

【出力形式】
1. すぐ転用できる仕組み・ルール（上位 3 件）: 何を解決するか／どう真似するか
2. 既存の職場ツールで代替できる要素: 社内チャット・ドキュメント・標準 AI だけで再現できる部分
3. 導入時の注意点: 権限・セキュリティ・運用負荷の観点で気をつけるべき点
4. 自部署への適用案: 次の業務課題に当てはめる場合の最小ステップ（課題：ここに自部署の課題を 1 行記入。未記入なら一般的な IT・事務部門を想定）

対象 URL: https://github.com/Seduce0068/Policy_discussion_casualconversation
```

## 構成

| パス | 責務 |
| --- | --- |
| `notes/` | 政策検討メモ。テーマごとに 1 ファイル、命名は `YYYY-MM-DD-topic.md` |
| `chats/` | 雑談記録。命名は `YYYY-MM-DD-topic.md` |
| `adr/` | アーキテクチャ決定記録。命名は `ADR-XXX-topic.md` |
| `reports/` | 技術報告書・評価レポート。命名は `YYYY-MM-DD-topic.md` |
| `templates/` | 新規文書の起点となるテンプレート（note / chat / report / adr） |
| `todo.md` | このリポジトリ固有のタスク。完了済みは `notes/2026-12-05-todo-archive.md` へ退避 |
| `scripts/` | 索引生成（`okf-index.rs`）とメタデータ検索（`okf-find.rs`） |
| `index.md` | リポジトリ全体の索引。配下の一覧は各ディレクトリの `index.md` |
| `log.md` | リポジトリ全体の運用ログ |
| `*/log.md` | 各コンテンツディレクトリの変更履歴 |
| `AGENTS.md` | エージェントと人間が共通で従う執筆・検証ルール |
| `scripts/` | 索引生成・メタデータ検索スクリプト（`okf-index.rs`、`okf-find.rs`） |
| `.githooks/` | pre-commit フック（索引の自動更新） |

- コンテンツディレクトリ（`notes/`、`chats/`、`adr/`、`reports/`）には
  `index.md` を置き、直下の文書を列挙する。
- `log.md` はルートと各コンテンツディレクトリに置く。
  ルートはリポジトリ全体、各ディレクトリは配下の文書変更を記録する。
- 初回のみ `git config core.hooksPath .githooks` を実行し、
  pre-commit フックを有効化する。
- フックはコミット前に `scripts/okf-index.rs` を実行し、
  各 `index.md` を自動更新してステージする。
- コンテンツ文書を変更して、そのディレクトリの `log.md` が
  ステージされていない場合、フックが追記を促す警告を出す。
- リポジトリ全体の変更でルート `log.md` がステージされていない場合も
  同様に警告する（コミットは継続する）。

## 文書の作り方

1. `templates/note.md` または `templates/chat.md` を複製する。
2. フロントマターの `title`、`description`、`tags` を埋める。
3. `generated.at` は RFC 3339 の明示オフセット付き時刻に更新する。
4. 本文の最初の見出しは `##` から始める。
5. 検証コマンドを実行し、markdownlint の警告を 0 件にしてから push する。
6. 所属ディレクトリの `index.md` は pre-commit フックが自動更新する。
   同じディレクトリの `log.md` に作業を追記する。
   リポジトリ全体の変更はルート `log.md` に追記する。

## 文書を探す

まず対象ディレクトリの `index.md` を読む。メタデータで絞る場合は
`okf-find` を使う。

```bash
# 型で絞る
rust-script scripts/okf-find.rs --type Note

# タグ 2 つを AND で絞る
rust-script scripts/okf-find.rs --tag okf --tag markdownlint

# 下書きのパスだけを出す
rust-script scripts/okf-find.rs --status draft -l

# 本文の全文検索は grep
grep -rn "キーワード" notes/ chats/ adr/ reports/
```

- 出力は TSV（`path`、`type`、`status`、`title`、`description`、`tags`）。
- `--text` は frontmatter とパスのみを対象にする。
- 一致なしの終了コードは 1。

## 検証

```bash
markdownlint -c .markdownlint.jsonc --dot notes/ chats/ adr/ reports/ \
  templates/ README.md AGENTS.md index.md log.md
rust-script scripts/okf-index.rs --check
```

## 参照

- [Open Knowledge Format (OKF)](https://github.com/GoogleCloudPlatform/knowledge-catalog/tree/main/okf)
- [RFC 3339](https://datatracker.ietf.org/doc/html/rfc3339)
- [markdownlint Rules](https://github.com/DavidAnson/markdownlint/blob/main/doc/Rules.md)
