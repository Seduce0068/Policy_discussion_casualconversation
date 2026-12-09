---
type: Note
title: "Thin Core・共通決定論ガード・2軸オーバーレイによる属性別ハーネス設計"
description: "既存15本のドメイン別ハーネス体系と0円スターター2案を接続し、決定論ガードの共通思想・配置分離・X知見からの補強部品を整理する"
tags:
  - harness
  - architecture
  - free-starter
  - x-knowledge
  - dsh-handoff
generated:
  by: "gemini"
  at: "2026-12-09T23:25:00+09:00"
status: "draft"
---

## 概要

[ハーネス設計 15 本の棚卸し統合](2026-12-05-harness-docs-consolidation.md) で整理された
「1 つの Core ＋ ドメイン別オーバーレイ ＋ 保証レベル 5 段」と、
PR #5（`2026-12-09-harness-review-and-free-starter.md`）で定義した完全 0 円構築 2 案（案 A: 一般人向け／案 B: 個人開発者向け）を
1 つのアーキテクチャとして接続し、2026-12-09 に評価した X 投稿知見からの補強部品を整理する。

## 基本思想: 決定論ガードの共通化と配置分離

「LLM の確率的な判断に頼らず、定型処理はスクリプト・自動化・単一バイナリ（Rust）へ落とし、
安全境界は静的検証・型・形式証明で縛る」という基本思想は、技術者向け・非エンジニア向け・教育機関向けを問わず全属性で共通とする。

一方で、**決定論コードをどこに配置・実行するか**は利用者の技術リテラシーに応じて分離する。

| 層 | 開発者向け（案 B / 現行ローカル構成） | 非エンジニア・教育機関・現場向け（案 A） |
| --- | --- | --- |
| 決定論ガードの配置 | 利用者ローカル（`policy-guard`、Rust CLI、CI） | 配布側・中間ゲート（CF Workers / Actions / 構造化フォーム） |
| 利用者から見えるUI | ターミナル、`dsh` / `agy` / `mise.toml` | ブラウザ完結、確認ボタン、コピー＆ペースト用テンプレ |
| データ制約 | 環境に応じてローカル閉域または Public | Public データ限定（PII・機密は自動フィルタまたは入力禁止） |

## 3 層構造（Thin Core ＋ 2 軸オーバーレイ）

現行の個人開発環境（Kubuntu / Rust / `dsh`）をそのまま全員の土台にすると非エンジニア適応が破綻するため、
環境依存を抜き出した **Thin Core** の上に 2 軸の差分を載せる。

1. **Thin Core（全属性共通の思想・安全規律）**
   - 事実・推測・未確認の分離、出典リンク必須、秘密情報・個人情報マスキング。
   - 保証レベル 5 段（参照 → 下書き → 承認後実行 → 事後監査 → 自律）と、送信・削除・金銭・不可逆操作の人間停止ゲート。
   - 分離職務（作成役と検証役を分ける／別セッション・別モデル監査）と、短コンテキスト引き継ぎ（[arXiv:2611.05306](https://arxiv.org/abs/2611.05306)）。
2. **差分①：実行環境アダプタ（技術レベル・OS 差分）**
   - **案 A（一般人・現場）**: Gemini 無料枠＋Gemini Notebook（1 冊 1 役割）＋Cloudflare Pages 静的配布。
   - **案 B（個人開発者）**: `mise.toml`＋公式 CLI 無料枠＋Tailscale 無料枠＋Gemini Task（Neon）別枠補完（Windows 環境のみ `install.ps1` 等を追加）。
3. **差分②：ドメインオーバーレイ（既存 15 本体系の職種・立場差分）**
   - 教育（年齢帯制限・誤削除防止）、医療・介護（閉域/匿名化・危機対応非委譲）、就活・SES（利益相反・偽装請負アラート）、クリエイター（権利確定禁止）等の禁止事項と承認境界だけを差し替える。

## X 知見からの補強部品（2026-12-09 評価分）

### 共通 Core・開発者向け（案 B）への反映候補

| 対象 | 出典 | 役割・取り込み方針（肥大化ゼロ原則） |
| --- | --- | --- |
| CLI バッチルール | [HeavenOSK Gist](https://gist.github.com/HeavenOSK/a398efb147a8fcc5efa07e74d6fbb254) | 独立した読取コマンドを 1 呼出に束ねるルールを `harness/agy/GEMINI.md` に 3 行追記 |
| Gemini Task 補完 | [@29meat_ai](https://x.com/29meat_ai/status/2128851836249534940) | `agy` / API と別枠かつ緩いクオータの Gemini Task（Neon）へ最適化・横断レビューを逃がす |
| 形式検証 4 状態規約 | [@cu30rry_](https://x.com/cu30rry_/status/2128461999642476678) | `policy-guard` 保守時 `in sync`/`updated`/`bug`/`blocked` 分類と不変条件維持・一時テスト未コミット |
| 品質・衛生・`agy` 運用 | [@cu30rry_](https://x.com/cu30rry_/status/2130630538746810829) / [@harisuke_ai](https://x.com/harisuke_ai/status/2128607984381219322) / [@memuringo7544](https://x.com/memuringo7544/status/2130241225202483388) | 根拠なき抽象レビュー禁止、定期タスク丸読みファイルの上限設定、`agy acp --login` と `agy usage` パース注意点 |
| 補助 CLI 群（検証枠） | [gh-secure](https://github.com/GitHubSecurityLab/gh-secure) / [mekiki](https://github.com/sahenjp/mekiki) / [RustScrapling](https://github.com/iiinno/RustScrapling) / [Gemini Decisions API](https://ai.studio/learn/getting-started-with-gemini-decisions-api) | `gh-secure` は `ss`/`vr`/`dep` 選択利用。他 3 件は MCP/スキル化せず CLI/単発で 2 週間 `measuring` |

### 非エンジニア・教育・職域別（案 A / 既存 15 本）への補強部品

| 対象領域 | 出典 | 組み込む設計部品 |
| --- | --- | --- |
| 案 A 配布基盤 | [@sora_biz](https://x.com/sora_biz/status/2128448002880917857) | Cloudflare Workers Static Assets（無料無制限）＋ Registrar 原価運用 |
| 教育・家庭・安全導線 | [@daifukujinji](https://x.com/daifukujinji/status/2128776339528597977) / [@kimuai08](https://x.com/kimuai08/status/2128489260777189551) / [@ai_jitan](https://x.com/ai_jitan/status/2129688872309395919) / [@asahi_ai_x](https://x.com/asahi_ai_x/status/2128692569194500223) | 変更前の「控え」作成、正解が分かる 3 行表テスト、Gemini Notebook の「1 冊 1 役割＋Drive 連携」 |
| 公式連携・誤削除防止 | [@ai_ai_ailover](https://x.com/ai_ai_ailover/status/2128436894300316056) | 削除ツールを持たない Google 公式 Gemini Notebook リモート MCP（`notebook.googleapis.com/mcp`） |
| 停止境界・定期衛生 | [@F8Q75WZwaibw](https://x.com/F8Q75WZwaibw/status/2128451766769643930) / [@nana39051ma](https://x.com/nana39051ma/status/2128090554051473538) / [@F8Q75WZwaibw（Muse）](https://x.com/F8Q75WZwaibw/status/2128716442896073025) | 「送信・削除・金銭は人が止める」線引き、定期タスク 6 要素の型、2 週未読タスクの自動停止 |
| 職域・共同編集保護 | [@sora_biz（Obsidian）](https://x.com/sora_biz/status/2125873365399593041) / [@addyosmani](https://x.com/addyosmani/status/2117512471930167377) | 読取専用＋追記専用受け口＋秘密情報フィルタの分離パターン、高リスク判断での認知的降伏防止 |

### 子ども育成・私生活（`education` / `family`）向けの補強部品

| 対象領域 | 出典 | 組み込む設計部品・安全前提 |
| --- | --- | --- |
| 子ども育成・学習 | [@asahi_ai_x（Notebook 8選）](https://x.com/asahi_ai_x/status/2130225636052701304) / [@masuda220](https://x.com/masuda220/status/2130511254938890482) / [@addyosmani](https://x.com/addyosmani/status/2117512471930167377) | 資料からの対話型学習サイト生成（周期表クイズ等）、負荷軽減・継続設計、「先に自分で仮説を立てる」認知的降伏防止ルール |
| 私生活・日常自動化 | [@F8Q75WZwaibw（Muse 15選）](https://x.com/F8Q75WZwaibw/status/2128716442896073025) / [@MakeAI_CEO（Maps）](https://x.com/MakeAI_CEO/status/2130307157786554590) / [@lucky_note_lab](https://x.com/lucky_note_lab/status/2130603363062460606) | 条件付き通知（悪天候・在庫一致時のみ）、店舗付近リマインド、Maps 連携、家計・献立・習慣・旅行の安全テンプレ化（外部 `SKILL.md` 直導入禁止、位置・家計の実データは閉域／匿名化限定） |

※ スキルパック大量導入系（1,600+ スキル集・出典不明の汎用 28 スキル等）は、コンテキスト肥大化と未監査リスクのため全属性で不採用とした。

## 次のアクション（Tier 1 実装対象）

- [ ] `Seduce0068/agents`: `harness/agy/GEMINI.md` へ CLI バッチルール（3 行）と
  Gemini Task 補完分業、および `references/` へ最小運用メモを追記する PR を作成する
- [ ] `Seduce0068/policy-guard`: 形式検証同期の 4 状態（`in sync` / `updated` / `bug` / `blocked`）と
  不変条件維持・一時テスト未コミット規約をドキュメントへ追記する
- [ ] `Seduce0068/Policy_discussion_casualconversation`: PR #5 マージ後に本ノートおよび
  `2026-12-05-harness-docs-consolidation.md` との整合（重複する接頭辞整理）を確認する
