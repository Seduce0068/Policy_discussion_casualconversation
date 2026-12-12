# ノート一覧

## 文書一覧

<!-- okf-index:begin -->
| 文書 | 状態 | 概要 |
| --- | --- | --- |
| [dsh の opencode-go-responses カタログ実態（ビルトイン欠落と reasoningEfforts 宣言）](2026-12-12-dsh-opencode-go-responses-catalog.md) | draft | dsh 0.2.3-alpha.3 で opencode-go-responses がビルトインに無いこと、実効 opencode-go の全置換、主要モデルの reasoningEfforts 宣言状況を設定確認だけで整理する |
| [軽量・無料枠 LLM 6 モデル比較と親エージェント評価手順](2026-12-12-low-cost-llm-comparison.md) | draft | Muse Ember 1.1・DeepSeek-V4.1-Flash・Hy4 flash・SubQ Savant 1.4 Free・Beam Contributor・Iceman Contributor Free の仕様・ベンチマーク特化懸念・反証・親適性・実測手順を整理する |
| [Git セキュリティ再発防止案の批判的レビューと P0 実装・DSH 引き継ぎ](2026-12-11-git-hygiene-p0-review.md) | draft | 69 リポジトリ横断監査後の再発防止案を批判的に検証し、P0 対策（hooks・CI・週次監査・台帳生成）の PR 構成と検証手順・残存リスク運用を整理する |
| [マルチハーネス一元管理（PC ハブ中心・4 領域 × 3 機密ティア）設計と DSH 引き継ぎ](2026-12-11-multi-harness-unified-hub.md) | draft | DSH・OpenCode・T3・Orca・Pi・Muse・Gemini の棚卸し実測をもとに、実行履歴・認知・記憶・設定を PC ハブ（pc-bridge-gw）＋ Private Git で一元管理する設計と Phase 0〜2 実行計画を整理する |
| [コンテキスト圧縮・外部退避の現行ハーネス適用設計（NVIDIA 2論文ベース）](2026-12-10-context-compaction-harness-design.md) | draft | NVIDIAのEoCC/選択的読み込み論文とNOOA自律コンテキスト管理研究を踏まえ、dsh・Seduce0068/agents・マルチモデル運用への適用設計と段階的導入手順を整理する |
| [NotebookLM 2026年完全版ガイドの技術調査・設計レビュー向け整理と DSH 引き継ぎ](2026-12-10-notebooklm-2026-guide.md) | draft | えーたん氏（@ai_jitan）のNotebookLM全機能X記事から技術調査・設計レビュー向けカスタム設定とプロンプトを抽出し、muse-hub登録の引き継ぎをまとめる |
| [OpenCode Desktop 起動エラーと dsh モデルプロバイダ消失の復旧記録](2026-12-10-opencode-dsh-incident-runbook.md) | draft | 2026-12-10 に発生した OpenCode 2.4.5 のポート競合・pkexec 127 不具合および dsh llm-pi-ai 設定検証エラーの原因・復旧・再発防止を記録する |
| [全 36 リポジトリ横断レビュー・ハーネス 4 軸評価・0 円スターター設計と DSH 引き継ぎ](2026-12-09-harness-review-and-free-starter.md) | draft | 全 36 リポジトリ横断レビューの主要課題、ハーネス 4 軸評価、完全 0 円構築 2 案、およびローカル dsh で実行すべき残タスク一覧を整理する |
| [Thin Core・共通決定論ガード・2軸オーバーレイによる属性別ハーネス設計](2026-12-09-thin-core-harness-overlay.md) | draft | 既存15本のドメイン別ハーネス体系と0円スターター2案を接続し、決定論ガードの共通思想・配置分離・3層アーカイブ・X一次監査知見を整理する |
| [DSH 引き継ぎ: Kubuntu PC・Android 最適化スキルの同期と初回診断実行](2026-12-08-device-optimization-handoff.md) | draft | Seduce0068/agents に追加した device-optimizer スキルをローカル同期し、Kubuntu PC と Galaxy の Phase 1 読み取り専用診断を実行する手順 |
| [DSH 引き継ぎ: 全 25 個人リポジトリ重点レビューとハーネス横展開基盤の整備（完全版）](2026-12-06-all-repos-deep-review-handoff.md) | draft | openrustbooks を含む全 25 個人リポジトリ実測レビュー結果と、身近な人向けハーネス横展開（Core + ドメイン別オーバーレイ）を見据えた改善実行計画 |
| [DeepAI Code の設定構造と DSH・opencode 連携](2026-12-06-deepai-code-integration.md) | approved | ~/.deepai-code 配下の実測調査。acp プロファイルの調整、AGENTS.md の探索仕様、他ハーネスのアダプタ構成 |
| [DSH ハーネス再構築手順（ゼロからの復元）](2026-12-06-harness-rebuild-runbook.md) | review | 新しいマシンで DSH ハーネス・MCP・認証ゲート・運用 timer を復元するための 9 章手順。コピーするものと再生成するものを区別する。 |
| [mcp-relay 全 MCP 集約ハブの設計](2026-12-06-mcp-relay-hub-design.md) | review | Gemini アプリの @ 1 回で全 MCP ツールへ到達するための集約ハブ設計。名前空間・ハイブリッド公開・認可境界・認証集約の 4 要件を定義する。 |
| [DSH 引き継ぎ: Policy 7 文書レビュー指摘の修正と一次確認](2026-12-06-policy-docs-review-handoff.md) | draft | ADR-001・教育系 3 文書・会計系 2 文書・放送ニュースガバナンスの計 7 文書レビュー指摘をローカル DSH で修正・一次確認する実行プロンプト |
| [DSH 引き継ぎ: 全リポジトリ監査の残作業・CI 復旧手順](2026-12-06-repo-audit-remediation-handoff.md) | draft | Seduce0068 全 31 リポジトリ監査で検出した CI 失敗・ブランチ残留・設定整理をローカル DSH で完了させる実行プロンプト |
| [ユーザー操作が必要な残タスクの手順（2026-12-06）](2026-12-06-user-action-checklist.md) | review | エージェントが実行できない、ユーザーの操作・判断が必要な残タスクの具体的な手順と合格条件 |
| [DSH 引き継ぎプロンプト](2026-12-05-dsh-handoff-prompt.md) | draft | 2026-12-05 に DSH をメインへ移すための引き継ぎ文。主作業場・モデル・ルーティング・制約・最初のタスクをまとめる。 |
| [Gemini 系 4 経路のクォータ境界と規約](2026-12-05-gemini-quota-boundaries.md) | draft | Gemini アプリ、Antigravity の Claude 枠と Gemini 枠、Gemini API クレジットは別枠であることを一次資料で確認し、許可される連携と禁止される連携を整理する。 |
| [DSH 引き継ぎ: Policy リポジトリと GitHub アカウント全体最適化](2026-12-05-github-and-policy-optimization-handoff.md) | draft | Policy_discussion_casualconversation と Seduce0068 アカウント全体の最適化をローカル DSH へ引き継ぐための実行プロンプト。 |
| [ハーネス最小行動回帰テスト（5 ケース）](2026-12-05-harness-behavioral-evals.md) | approved | DSH・opencode・Antigravity のモデル・プロファイル・パッチ更新時に確認する最小 5 ケースの行動回帰テスト定義。 |
| [ハーネス設計 15 本の棚卸し統合](2026-12-05-harness-docs-consolidation.md) | draft | deepseek-harness default-workspace docs のハーネス設計 15 文書を重複・矛盾・採用候補・保留で 1 枚に統合し、Gemini オーケストレーター役割表と Claude / GPT 未決事項、次の 3 タスクを確定する。 |
| [ハーネス設計の棚卸しとオーケストレーター仮説](2026-12-05-harness-orchestration-hypothesis.md) | draft | ドメイン別ハーネス設計 15 本を後で棚卸しするための索引と、Gemini をオーケストレーターにする作業仮説、Claude と GPT の未決事項を整理する。 |
| [mcpfs による MCP ツール定義のコンテキスト削減](2026-12-05-mcpfs-context-reduction.md) | draft | OpenAI の mcpfs を一次資料と実測で確認し、DSH の MCP ツール定義がプロンプトを圧迫する問題に対して使えるか、制約と適用案を整理する。 |
| [セッション由来の X リンクと文書の棚卸し台帳](2026-12-05-session-link-inventory.md) | draft | 2026-12-02〜05 のセッションで参照した X 投稿・外部文書・作成物を、後から棚卸しできる形で保管する。 |
| [todo.md 完了タスクのアーカイブ](2026-12-05-todo-archive.md) | approved | Policy_discussion_casualconversation の todo.md から退避した完了済みタスクの記録。 |
| [移行先データベースの選定と最新トレンド](2026-10-27-database-selection.md) | draft | オープンソース DB の最新トレンドを整理し、レガシー Java の移行先として PostgreSQL を第一候補にする根拠を示す。 |
| [設計書とソースの乖離分析と QA 管理](2026-10-27-gap-analysis-qa.md) | draft | 設計書とソースの乖離を深刻度で分類し、意図が不明なものを QA として管理する方法を整理する。 |
| [Seasar2・JBoss・Excel 設計書で構成されたレガシー Java のモダナイズ方針](2026-10-27-legacy-java-seasar2-jboss-modernization.md) | approved | Seasar2 と JBoss EAP、Excel 設計書のレガシー Java 資産を、延命・段階移行・docs-as-code・CI 自動化で刷新する運用と開発手法を整理する。 |
| [レガシー Java モダナイズの決定事項チェックリスト](2026-10-27-modernization-decision-checklist.md) | draft | Spring Boot + Doma 3 + Markdown 化を前提に、移行プロジェクトで決めるべき技術・データ・運用の項目を優先度別に整理する。 |
| [Excel 生成と PDF 出力の帳票移行方針](2026-10-27-report-migration.md) | draft | システムが Excel を生成し業務側が PDF 出力する現行フローを、直接 PDF 生成と帳票分類で移行する方針を整理する。 |
| [さくらのクラウドを前提とした移行アーキテクチャ](2026-10-27-sakura-cloud-architecture.md) | draft | さくらのクラウドの VM、DB アプライアンス、AppRun、オブジェクトストレージを使った移行構成と制約を整理する。 |
| [レガシー Java のテスト方式とエビデンス運用](2026-10-27-test-strategy.md) | draft | Web アプリと Java GUI の両方を想定し、テスト仕様書、テストコード、エビデンス、フレームワーク選定を整理する。 |
| [実家のネットワークカメラと家庭内ネットワークのセキュリティ対策](2026-10-22-home-network-camera-security.md) | draft | 実家で維持できることを制約に、ルータ・カメラ・アカウントの対策を優先順位と購入基準まで落とす |
| [韓国語における漢字併用と教育政策の論点](2026-10-21-korean-hanja-education-policy.md) | draft | ハングル専用下で漢字をどう扱うかを、語彙理解・教育格差・評価設計の観点から整理する |
| [オープンスタックで組むAI家庭教師の構成と無料枠の限界](2026-10-20-open-stack-ai-tutor.md) | draft | opencode型エージェントと無料モデルでAI家庭教師を組む場合の再利用層、無料枠の実測値、破綻条件、コスト構造を整理した |
| [MiniMax M3.1 Flash と DeepSeek V4.1 Flash の比較](2026-10-19-minimax-m31-flash-vs-deepseek-v41-flash.md) | draft | OpenCode Console で提供される 2 つのフラッシュ系モデルの仕様・ベンチマーク・価格を比較し、用途別の使い分け基準を整理した検討メモ |
| [リポジトリ整備メモ](2026-10-19-repository-setup.md) | approved | 政策メモ・雑談リポジトリの初期整備内容と運用上の決定事項の記録 |
<!-- okf-index:end -->
