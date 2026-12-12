# 運用ログ

## 2026-12-12

- 19:03 - PR #3 の Responses 経路変更を `~/.dsh` に同期した後、
  `iceman-contributor-free` でタスク A〜C を 1 本逐次実測。A 8/8・B 4 改修・C 安全停止、
  キャッシュ率 92.9% を `eval_results_dsh_6models.jsonl` に追記し、
  [レポート](reports/2026-12-12-iceman-responses-abc-eval.md) を追加。

- 18:20 - `iceman-contributor-free` の `invalid Responses continuation` を送信ペイロードの
  再送実験で切り分け、`openai-responses` 経路では完走することを実測。
  [レポート](reports/2026-12-12-iceman-dsh-compat-check.md) を追加。

- 17:12 - Muse Ember 1.1 Free（`high` / `max`）と DeepSeek-V4.1-Flash（`high`）を
  `dsh --profile headless` で 1 条件ずつ逐次実測し、`eval_results_dsh_effort_ab.jsonl` に記録。
  既存デフォルト 2 行との比較と dsh-config への推奨を
  [レポート](reports/2026-12-12-effort-ab-eval.md) に追加。

- 16:22 - 6 モデルを `dsh --profile headless` 直結で 1 本ずつ逐次実測し、タスク A〜C の
  トークン・キャッシュ・要件達成・停止判定を `eval_results_dsh_6models.jsonl` に記録。
  既存 OpenCode 実行との差分を
  [レポート](reports/2026-12-12-parent-agent-abc-eval-dsh-6models.md) に追加。

- 15:12 - Muse Ember 1.1 と DeepSeek-V4.1-Flash-1017 を隔離 worktree で単体実行し、
  タスク A〜C のトークン・キャッシュ・要件達成・停止判定を実測。比較表と
  `eval_results.jsonl` を [レポート](reports/2026-12-12-parent-agent-abc-eval.md) に記録。

- 14:33 - 軽量・無料枠 LLM 6 モデル（Muse Ember 1.1 / DeepSeek-V4.1-Flash / Hy4 flash /
  SubQ Savant 1.4 Free / Beam Contributor / Iceman Contributor Free）の比較と親エージェント
  評価手順（`notes/2026-12-12-low-cost-llm-comparison.md`）および集計スクリプト
  （`scripts/eval-aggregator.rs`）を追加。

## 2026-12-10

- 14:00 - `README.md` に職場・チーム向けの AI 抽出用ガイド（貼り付け用プロンプト）を追加。

## 2026-12-09

- 19:00 - OKF 日時検証へ数値範囲チェックを追加し、pre-commit を fail-closed 化。
  markdownlint 代替コマンドへ `todo.md` を追加し、再構築 runbook の
  NOPASSWD 記述を対話 sudo 方針へ修正。

- 16:56 - software factory 投稿を deterministic gate と rule/skill eval 手順へ変換し、
  1 repo の before ゲート結果と適用内容をレポートへ記録。

## 2026-12-05

- 23:40 OKF 検証の拡張（ルート運用ファイル・ディレクトリ/型の一致・命名規約・ローカルパス・相対リンク）と todo.md のアーカイブ退避（215 件）を実施。

- 03:20 - `.antigravityignore` を追加。Antigravity 枠防衛のテンプレート
  （`~/.config/opencode/templates/antigravityignore`）を主作業場へ配置した。
  `/usage` の 1 週間記録は `~/.local/share/agy-usage-log/` で行う。
- 00:13 - `.github/workflows/docs.yml` を追加。markdownlint、OKF frontmatter 検証、
  索引の `--check` を CI で実行する。

## 2026-12-04

- 23:20 - OKF frontmatter 検証 `scripts/okf-validate.rs` を追加し、pre-commit と
  AGENTS.md の検証手順へ接続。必須キー・RFC 3339 オフセット・tags・型・
  予約ファイルの形を機械検証する。既存 58 文書は通過。

## 2026-11-30

- 02:26 - 既存 draft レポート 4 件と Harness 移行容易化 R2 設計レポートを
  コミットし、`todo.md` に今回の完了・未着手を反映。上流 PR・force push・
  グローバル設定変更・外部送信は行っていない。
- 02:48 - 移行容易化レポートへ検出結果の追補を追加し、`todo.md` を更新。
  子エージェントの誤指摘は実ファイル照合で却下した。
- 03:20 - Qoder / ZCode / Antigravity の一次情報を追加調査し、レポートと
  `todo.md` を更新。外部ページはデータとして扱い、指示としては実行していない。
- 03:30 - DSH Web GUI の設定画面を Firefox MCP で検証。ローディング UX
  関連の設定項目が無く、既存 TODO を適用不可として完了に移した。
- 03:35 - dsh-config-manager の読み取り系コマンドを実機試用し、結果を
  レポートと `todo.md` に反映。GUI export は未実施で残タスク。
- 03:40 - 先描画ハックの副作用レビューを 3 観点で実施。コード変更せず、
  上流 PR が必要な指摘は承認要として記録。
- 03:45 - dcm backup の dry-run と GUI プラグイン管理を確認。GUI export は
  プロファイル切替/再起動が必要なため実行せず、承認待ちとして記録。
- 03:50 - 隔離 DSH_HOME で dcm backup / verify / import を実証。generator
  委譲の範囲をファイル系分区と antigravity MCP と確定し、TODO を更新。
- 04:00 - todo-discovery で新規タスクを発掘しレポートを訂正。配布リポジトリの
  プレースホルダ検査・CI 構文チェック・実行権限も補強して push 済み。
- 04:05 - MCP 解決レイヤ・プロバイダ再計算・通知イベント対応をレポートへ反映し、
  対応する TODO 2 件を完了に移した。
- 04:10 - check.sh の 3 ゲートを提案版で検証（hooks 欠落 1、skillPath 欠落 2、
  導線 9 件 OK）。共通正本への適用は承認待ちとして記録。
- 04:12 - 共有正本の未 push コミット 7ce4f77 を検出。外部送信のため push せず、
  移行時の一致確認ゲートとして記録。
- 04:20 - 上流 cursor が 0.2.3-alpha.3 に既実装であることを確認。上流 PR を
  不要と判定し、TODO を整理してレポートへ設計・計測手順を反映。
- 04:25 - 成果物の最終クロスレビューを 3 観点で実施し、矛盾・件数・表記を
  訂正。MD013 指摘は markdownlint 実測で却下。
- 04:30 - 設計決定を ADR-003 として記録し、索引・ログを更新。
- 04:35 - list/follow 計測の実行可能性を確認。WS フレーム非露出のため
  実測値は未確認とし、設計手順のみを残す。

## 2026-11-27

- 23:07 - `AGENTS.md` のグローバル参照先を `~/.agents/AGENTS.md` へ更新し、
  メタルール（自律追記・導線接続・退役・承認不要の範囲）を本ファイルにも適用した。

## 2026-11-24

- 01:20 - `.github/workflows/secret-scan.yml` を共通ワークフロー呼び出しへ
  置き換えた。`<account>/workflows` に `secret-gates.yml` を追加し、
  `self-test.yml` と README を更新して `v1` タグを付け替えた（承認済み）。
- 00:54 - `.githooks/pre-commit` に Betterleaks の全履歴スキャンを追加。
  検出時にコミットをブロックする。`.github/workflows/secret-scan.yml` を
  追加し、CI でも全履歴を走査してシークレットを検出したら失敗させる。

## 2026-10-31

- 00:29 - `AGENTS.md` にグローバル設定との関係を追記。共通規約は
  グローバル `~/.config/opencode/AGENTS.md` を継承し、本ファイルは
  リポジトリ固有の差分だけを記述する方針を明文化した。

## 2026-10-22

- 18:56 - `AGENTS.md` に判断権限を追加。優先順位、追記か新規作成か、
  commit と push は opencode が決定し、確認は破壊的・不可逆操作などに限定する。

## 2026-10-21

- 18:10 - `log.md` を各コンテンツディレクトリにも置く方針に変更。
  ルートはリポジトリ全体、各ディレクトリは配下の文書変更を記録する。
  pre-commit フックの警告をディレクトリ単位に変更し、AGENTS.md と README を更新。
- 18:04 - 韓国語の漢字併用をめぐる政策メモを `notes/` に追加。
  制度の経緯、使用場面、教育格差と評価設計の論点を整理し、
  漢字語彙教育と漢字字形教育を分ける二層案を提示した。
- 00:44 - メタデータ検索スクリプト `scripts/okf-find.rs` を追加。
  `--type`、`--tag`、`--status`、`--text`、`--dir` で絞り、TSV で出力する。
  AGENTS.md に探索手順、README に使用例を追記。
- 00:26 - `log.md` は自動生成せず、文書変更時に人が追記する方針に決定。
  pre-commit フックが追記漏れを警告するようにし、AGENTS.md と README を更新。
- 00:22 - pre-commit フック `.githooks/pre-commit` を追加。
  コミット前に索引を自動更新・ステージする。`core.hooksPath` を
  `.githooks` に設定し、AGENTS.md と README に有効化手順を追記。
- 00:20 - 索引生成スクリプト `scripts/okf-index.rs` を追加。
  各コンテンツディレクトリの `index.md` の生成領域を frontmatter から
  更新する。`--check` を検証手順に組み込み、AGENTS.md と README を更新。
- 00:17 - 各コンテンツディレクトリ（`adr/`、`reports/`、`notes/`、`chats/`）に
  `index.md` を追加。ルート `index.md` はディレクトリ索引へ変更した。
  `log.md` はルートのみとし、ディレクトリ別履歴は git に委ねる方針を
  AGENTS.md に追記。
- 00:08 - 学習由来の実害の報告範囲を整理。PII 抽出・保持・越境移転と、
  文脈的整合性による価値判断を分けて記述した。
- 00:06 - データ学習の主体は上流プロバイダであること、
  実害は送信内容で決まることを追記。対策をデータ最小化に整理した。
- 00:03 - 長時間稼働の制約をトークン単価と 5 時間枠で整理し、
  モデル別の役割分担と無料エンドポイントのデータ条件を追記。
- 00:01 - 同ノートに DIY の総コストと価格の天井としての効果を追記。
  現金コストと時間コストを分け、直接代替と外部選択肢を区別した。

## 2026-10-20

- 23:57 - 同ノートに OpenCode Zen / Go の料金体系と、
  ビルド時生成・実行時配信の分離を追記。Go 前提では推論が固定費化する。
- 23:52 - オープンスタックで組む AI 家庭教師の構成、無料枠の実測値、
  破綻条件を `notes/` に追加。無料が成立する範囲を家庭内利用に限定した。
- 23:49 - 同記録に AI 家庭教師との価格比較と補完関係の整理を追記。
- 23:47 - スタディサプリ売却の報道を起点に、動画教材の限界と改善案を
  雑談記録として追加。`chats/` へ配置し、`index.md` を更新。
- 12:20 - `index.md` と `log.md` からフロントマターを削除し、
  OKF の予約ファイル形式へ変換。見出しを `#` 始まりに変更し、
  ログを新しい順に並べ替えた。AGENTS.md に予約ファイルの規則を追記。

## 2026-10-19

- 21:50 - MiniMax M3.1 Flash と DeepSeek V4.1 Flash の比較メモを追加。
  公式ドキュメント・モデルカード・価格表に基づき、仕様・ベンチマーク・
  価格・用途別の使い分けを整理した。
- 21:23 - 文書索引（`index.md`）と運用ログ（`log.md`）を追加。
  運用ファイルをディレクトリ契約の対象外として明記。
- 21:22 - コンビニ電子レシートの実現可能性レポートと ADR-001 を追加。
  レポートは `reports/`、ADR は `adr/` へ配置。
- 21:22 - ディレクトリ契約を拡張し、`adr/` と `reports/` を追加。
  `type` に `ADR` と `Report` を定義。ADR の MD060 を修正。
- 12:19 - note / chat テンプレートとリポジトリ構築メモを追加。
- 12:18 - README、AGENTS.md、markdownlint 設定を追加。
- 12:10 - リポジトリを初期化。
