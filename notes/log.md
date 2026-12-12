# ノート更新履歴

## 2026-12-12

- 18:01 - [Google Drive HTML ネイティブプレビュー監査とエージェント自動出力設計](2026-12-12-google-drive-html-preview.md) を追加。
  2026-12-10 発表の Drive HTML プレビュー・Google Sites 連携の一次情報監査、実測結果（MIME 自動変換回避・未展開確認）、単一 HTML 自動出力設計を整理。
- 13:45 - Gemini 作成 PR 6 件をマージ（agents#13 / muse-hub#7 / workflows#4 /
  policy-guard#7 / dsh-config#2 / Policy#13）。`~/.dsh` の平文 15 キーを fnox へ移行し、
  diverged 3 リポを解消。
- 12:55 - pc-bridge-mcp を main（c4862c7）へ同期し、1GiB 以上の Rust target 45 件を
  cargo clean（稼働バイナリ 6 リポジトリは除外）＋標準キャッシュ整理。ディスク 87% → 52%。
- 12:35 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md)
  に Phase 2（gateway allowlist・Memory MCP 鮮度・hub-collect 更新・pc-bridge 軽微修正）を記録。
- 12:05 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md)
  に Phase 1 仕上げ（pc-bridge Private PR、agent-hub ローカルゲート、OpenCode PR、
  夜間タイマー修復、ディスク調査）を記録。
- 11:05 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md)
  に Phase 1（pc-bridge 独立化・agent-hub 初期構築・Rust コレクタ・hub 4 ツール）の結果とブロッカーを追記。

## 2026-12-11

- 21:15 - [Git セキュリティ再発防止案の批判的レビューと P0 実装・DSH 引き継ぎ](2026-12-11-git-hygiene-p0-review.md) を追加。
  69 リポジトリ監査後の再発防止案レビューと P0 実装 PR（`workflows#4`・`policy-guard#7`・`dsh-config#2`）の
  構成・検証手順・残存リスク運用を整理。
- 23:35 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md)
  に Pi / Orca 退役、Hermes 停止待機、T3 Code テレメトリ停止の Phase 0 追記結果を記録。
- 23:15 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md) へ確定したハーネス布陣を追記。
  DSH / OpenCode / Gemini / Muse / Antigravity / T3 Code 継続、Hermes v1.0.0 待機・検証、
  Pi / Orca 退役の役割・権限区分を反映。
- 22:40 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md) に
  Phase 0 実施結果と残課題を追記。平文トークンの fnox 退避、failed unit 4 件の解消、
  `~/.agents` ドリフト整理、全ローカルリポジトリの ff-only 同期を記録。
- 21:35 - [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md) を追加。
  全 8 環境（DSH / OpenCode / T3 / Orca / Pi / Antigravity / Muse / Gemini）の棚卸し実測をもとに、
  `pc-bridge-gw` 拡張・Rust 日次集約・Private Git 正本・3 機密ティア分離の設計と Phase 0〜2 計画を整理。

## 2026-12-10

- 21:58 - [コンテキスト圧縮・外部退避の現行ハーネス適用設計（NVIDIA 2論文ベース）](2026-12-10-context-compaction-harness-design.md) を追加。
  EoCC/選択的読み込みと NOOA 自律コンテキスト管理（Context Anxiety 対策）を踏まえ、`dsh` 向けの外部退避・引き継ぎ書・圧縮しきい値設計と段階導入計画を整理。
- 21:57 - [NotebookLM 2026年完全版ガイドの技術調査・設計レビュー向け整理と DSH 引き継ぎ](2026-12-10-notebooklm-2026-guide.md) を追加。
  えーたん氏（`@ai_jitan`）の NotebookLM 全機能 X 記事から技術調査・設計レビュー向けの
  カスタム設定 2 種・プロンプト 5 種・運用メモを抽出し、`muse-hub` 登録の引き継ぎを記録。
- 18:04 - [OpenSource スタックの AI チューター活用](2026-10-20-open-stack-ai-tutor.md) を再構成。学習利用の実害と文脈的整合性を節として分離し、データ条件と法務要件の整理を追記。
- 01:37 - [OpenCode Desktop 起動エラーと dsh モデルプロバイダ消失の復旧記録](2026-12-10-opencode-dsh-incident-runbook.md) へ対応状況を追記。
  `llm-pi-ai` input 検証の `config-audit.sh` 組み込み、Mnemon への知見同期、
  `opencode.service`（49374）と Desktop managed service（49375）の分離確認を記録。
- 01:20 - [OpenCode Desktop 起動エラーと dsh モデルプロバイダ消失の復旧記録](2026-12-10-opencode-dsh-incident-runbook.md) を追加。
  OpenCode 2.4.5 のポート 49374 競合・`pkexec` 127 不具合と、`dsh` の `llm-pi-ai` `input` 検証エラーの復旧・再発防止を記録。

## 2026-12-09

- 23:25 - [Thin Core・共通決定論ガード・2軸オーバーレイによる属性別ハーネス設計](2026-12-09-thin-core-harness-overlay.md) を追加。
  既存 15 本体系・PR #5 の 0 円 2 案・決定論ガード配置分離・X 知見補強部品を統合整理。
- 19:02 - ハーネス再構築 runbook の sudoers 記述を対話 sudo 方針へ修正。
  `99-<user>-nopasswd.disabled` を正本として扱う。

## 2026-12-08

- 16:25 - [DSH 引き継ぎ: Kubuntu PC・Android 最適化スキルの同期と初回診断実行](2026-12-08-device-optimization-handoff.md) を追加。
  `Seduce0068/agents` の `device-optimizer` スキル同期と、Kubuntu PC / Galaxy の Phase 1 診断手順を整理。

## 2026-12-06

- 18:59 - [DSH 引き継ぎ: Policy 7 文書レビュー指摘の修正と一次確認](2026-12-06-policy-docs-review-handoff.md) を追加。
  ADR-001 の誤字・JDLA 誤記修正、open-stack 計算修正、会計 v3・放送ニュース・教育 DX の不整合解消と一次確認タスクを整理。
- 18:36 - [DSH 引き継ぎ: 全 25 個人リポジトリ重点レビューとハーネス横展開基盤の整備（完全版）](2026-12-06-all-repos-deep-review-handoff.md) を更新。
  `openrustbooks` の重点レビュー残課題・PR #1 確認・Fork 6 件の棚卸し方針を統合。
- 18:31 - [DSH 引き継ぎ: 全 24 個人リポジトリ重点レビューとハーネス横展開基盤の整備](2026-12-06-all-repos-deep-review-handoff.md) を追加。
  全 24 リポ実測結果と身近な人向けハーネス横展開（Core + オーバーレイ分離）の優先計画を整理。
- 17:51 - [DSH 引き継ぎ: 全リポジトリ監査の残作業・CI 復旧手順](2026-12-06-repo-audit-remediation-handoff.md) を追加。
  全 31 リポ監査の反映済み設定・作成済み PR 3 件と、ローカル DSH 向け残作業を整理。
- 02:56 mcp-relay 全 MCP 集約ハブの設計ノート `2026-12-06-mcp-relay-hub-design.md` を追加（名前空間・ハイブリッド公開・認可境界・認証集約の 4 要件、R4 指摘 4 件を反映）。

- 02:09 - [DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化](2026-12-05-github-and-policy-optimization-handoff.md) のタスク E を更新
  （`Exa` / `Tavily` を両方維持し、標準 Web 検索・`Context7` 含む 4 系統で役割分離する方針へ修正）。
- 01:46 - [DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化](2026-12-05-github-and-policy-optimization-handoff.md) にタスク E
  （`mcp-relay` 全 MCP 集約ハブの設計・実装検討）を追加。

## 2026-12-05

- 23:48 ハーネス最小行動回帰テスト（5 ケース）の定義書 `2026-12-05-harness-behavioral-evals.md` を追加。

- 23:40 todo.md の完了 215 件を `2026-12-05-todo-archive.md` へ退避し、索引を更新。

- 23:14 - [DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化](2026-12-05-github-and-policy-optimization-handoff.md) にタスク D
  （`okf-validate.rs` の自己修復エラー文面化と最小行動 eval 5 ケース定義）を追加。
- 22:25 - [DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化](2026-12-05-github-and-policy-optimization-handoff.md) にタスク C
  （`~/.agents/AGENTS.md` への Memory MCP ブートストラップ規約追記）を追加。
- 22:06 - [DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化](2026-12-05-github-and-policy-optimization-handoff.md) を追加。
  Policy リポジトリと Seduce0068 アカウント全体の最適化タスクをローカル DSH へ引き継ぐプロンプトを配置。
- 13:40 - [mcpfs による MCP ツール定義のコンテキスト削減](2026-12-05-mcpfs-context-reduction.md) に
  実装結果を追記。firefox / playwright / exa / memory の 4 サーバー 73 ツールを
  `~/.local/share/mcpfs/mnt` へ移し、systemd user unit で常駐。MCP サーバーは 12 → 8。
  `cordis.patch.yml` が再起動なしで反映されること、firefox が 2 箇所定義されていたことを記録。
- 13:22 - [mcpfs による MCP ツール定義のコンテキスト削減](2026-12-05-mcpfs-context-reduction.md) を追加。
  @yokawasa の投稿を発端に openai/mcpfs を一次資料と実測で確認（ビルド 1 分 08 秒、
  FUSE マウント・検索・ツール実行まで通過）。DSH の 12 名前空間・約 180 ツールの固定コストに対し、
  常用は直接 MCP・低頻度だけ mcpfs のハイブリッドを提案。
- 13:10 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) に
  「接続方式の再確認」を追記。規約第 6 条の原文、DSH からの CLI 呼び出し可、
  `agy acp` の実測（initialize → session/new → set_config_option → prompt、入力 25,120 トークン）、
  ミートプロンプトプロキシの要否、制約を整理。`agy usage --json` を CLI で取れる
  事実を確認し、前回の「TUI 内スラッシュコマンド」記録を訂正。
- 03:15 - [ハーネス設計 15 本の棚卸し統合](2026-12-05-harness-docs-consolidation.md) を追加。
  swarm-research（R2 6 担当 / R3 横断 / R4 敵対照合）で重複 P1〜P10 と
  不整合 V1〜V10 を検証し、Gemini 役割表と次の 3 タスクを確定。
- 01:49 - `AGENTS.md` に主作業場（DSH メイン、opencode は無料リレー）を追記。
  [DSH 引き継ぎプロンプト](2026-12-05-dsh-handoff-prompt.md) を追加。
- 01:25 - [ハーネス設計の棚卸しとオーケストレーター仮説](2026-12-05-harness-orchestration-hypothesis.md) を追加。
  Gemini をオーケストレーターの第一候補、Claude 未定、GPT 未契約として 15 本の索引を置いた。
- 01:22 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) を更新。
  Gemini アプリの調査・下書きを Task + Gemini 4 Neon に固定。
- 01:20 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) と
  [セッション由来の X リンク台帳](2026-12-05-session-link-inventory.md) を更新。
  Antigravity の 5 時間・週次枠、3 バケツ、Drive 中継、`.antigravityignore` を追記。
- 01:16 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) を更新。
  Google AI Pro の Colab 特典（199.76 compute units）を追記。
- 00:50 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) に
  `gemini-proxy.py` のルーティングと人手リレーを追記。
- 00:39 - [セッション由来の X リンクと文書の棚卸し台帳](2026-12-05-session-link-inventory.md) を追加。
  2026-12-02〜05 の X 103 件（ユーザー投入 90 件）と外部文書 410 件を
  `~/.local/share/session-archive/2026-12-05/` に保存し、テーマ別の TODO を置いた。
- 00:29 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) を更新。
  Colab の `agy` 同梱と、Colab の計算資源・Antigravity のモデル枠が別であることを追記。
- 00:13 - [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) を追加。
  Gemini アプリ、Antigravity の Gemini 枠・Claude 枠、Gemini API クレジットが別枠であることと、
  OAuth トークンの外部持ち出し禁止・CLI/subagent 連携の許可を一次資料で整理。

## 2026-10-28

- 18:30 - [ADR-002](../adr/ADR-002-spring-boot-doma3-excel-to-markdown.md) と
  [移行先データベースの選定と最新トレンド](2026-10-27-database-selection.md) を更新。
  パフォーマンスは優先度の高い要件とせず、現行同等の確認だけ行う方針に変更。
- 18:22 - [ADR-002](../adr/ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  DB を Oracle 26AI Free、ビルドを Gradle、画面を Thymeleaf、バッチを Spring Batch に変更。
- 18:22 - [移行先データベースの選定と最新トレンド](2026-10-27-database-selection.md) を更新。
  Oracle 26AI Free を第一候補に変更。

## 2026-10-27

- 23:40 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を更新。
  DB アプライアンスの機能と価格の評価を追記。
- 23:37 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を更新。
  DB アプライアンスの価格表を追記。
- 23:33 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を更新。
  外部マネージド PostgreSQL のコスト目安を追記。
- 23:29 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を更新。
  外部マネージド PostgreSQL の候補と接続方式を追記。
- 23:25 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を更新。
  PostgreSQL は自動更新の対象外で、メジャーバージョンは作成時に固定される旨を追記。
- 23:21 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を更新。
  PostgreSQL 15 の EOL はコミュニティの期限であり、さくらのクラウドの期限ではない旨を明確化。
- 23:01 - [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) を追加。
  VM、DB アプライアンス、AppRun、オブジェクトストレージの構成と制約を整理。
- 22:55 - [移行先データベースの選定と最新トレンド](2026-10-27-database-selection.md) を追加。
  PostgreSQL を第一候補とし、最新トレンド、比較、移行の注意を整理。
- 22:00 - [Excel 生成と PDF 出力の帳票移行方針](2026-10-27-report-migration.md) を更新。
  Excel の必要性を QA に追加し、直接 PDF 生成の第一候補を Typst に変更。
- 21:28 - [Excel 生成と PDF 出力の帳票移行方針](2026-10-27-report-migration.md) を追加。
  現行フロー、移行方式、技術選定、テスト、リスク、QA 条件を整理。
- 21:24 - [設計書とソースの乖離分析と QA 管理](2026-10-27-gap-analysis-qa.md) を追加。
  乖離の分類、深刻度、QA の項目と運用、テンプレートを整理。
- 20:52 - [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) を更新。
  JPEG XL を採用せず、WebP を既定とする方針に変更。
- 20:43 - [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) を更新。
  Edge 155 の JPEG XL 対応が公式に未確認である旨を追記。
- 20:40 - [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) を更新。
  画面キャプチャの画像形式を JPEG XL に変更し、変換と表示の条件を追記。
- 20:37 - [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) を更新。
  画面状態のスナップショット、活性・非活性、文字制限、エビデンスの軽量化を追記。
- 20:28 - [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) を更新。
  レビュー対象物のテキスト化と、バイナリを証跡として扱う方針を追記。
- 20:06 - [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) を追加。
  Web と Java GUI のテスト方式、テスト仕様書、テストコード、エビデンス、フレームワーク選定を整理。
- 20:02 - [レガシー Java モダナイズの決定事項チェックリスト](2026-10-27-modernization-decision-checklist.md) を更新。
  人間が担う役割と、判断をボトルネックにしない進め方を追記。
- 19:54 - [レガシー Java モダナイズの決定事項チェックリスト](2026-10-27-modernization-decision-checklist.md) を更新。
  初期セットアップの順序、出口条件、容量と解析の前提、現行機能の保証を追記。
- 19:48 - [レガシー Java モダナイズの決定事項チェックリスト](2026-10-27-modernization-decision-checklist.md) を追加。
  設計の前提、データ、運用の残りの決定事項を優先度別に整理。
- 19:43 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を更新。
  JDK を Azul Zulu 25（無償版）に確定し、標準 API に限定する方針を追記。
- 19:38 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を更新。
  移行は内製主体とし、外部には短期のレビューを求める方針を追記。
- 19:33 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を更新。
  有償サポートを必須としない方針を追記。
- 19:26 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を更新。
  JDK ディストリビューションを Azul Zulu 25（第一候補）と Amazon Corretto 25（代替）に決定。
- 19:20 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を更新。
  Java 25 LTS の採用に合わせて ADR-002 と整合させた。
- 18:52 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を更新。
  Spring Boot 4.x + Doma 3、Excel の Markdown 化の決定を反映し、status を approved に変更。
- 18:27 - [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) を追加。
  Seasar2/JBoss EAP の寿命、移行方式、Excel 設計書の SSOT 化、CI 自動化、opencode 活用を整理。

## 2026-10-22

- 18:50 - [実家のネットワークカメラと家庭内ネットワークのセキュリティ対策](2026-10-22-home-network-camera-security.md) に
  セキュアバイデフォルトの難しさと成立条件を追記。
- 08:44 - [実家のネットワークカメラと家庭内ネットワークのセキュリティ対策](2026-10-22-home-network-camera-security.md) を追加。
  脅威モデル、優先順位、ルータ・カメラ・アカウントの設定、購入基準を整理。

## 2026-10-21

- 18:08 - ディレクトリ別の更新履歴を開始。
- 18:04 - [韓国語の漢字併用と教育政策](2026-10-21-korean-hanja-education-policy.md) を追加。
- 00:08 - [オープンスタック AI 家庭教師](2026-10-20-open-stack-ai-tutor.md) に
  無料枠、料金、長時間稼働、データ学習、実害の論点を追記。

## 2026-10-20

- 23:52 - [オープンスタック AI 家庭教師](2026-10-20-open-stack-ai-tutor.md) を追加。

## 2026-10-19

- 21:48 - [MiniMax/DeepSeek 比較](2026-10-19-minimax-m31-flash-vs-deepseek-v41-flash.md) を追加。
- 12:17 - [リポジトリ整備メモ](2026-10-19-repository-setup.md) を追加。
