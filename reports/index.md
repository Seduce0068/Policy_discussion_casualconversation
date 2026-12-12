# レポート一覧

## 文書一覧

<!-- okf-index:begin -->
| 文書 | 状態 | 概要 |
| --- | --- | --- |
| [dsh reasoningEffort A/B 実測（Muse Ember 1.1 Free high/max・DeepSeek-V4.1-Flash high）](2026-12-12-effort-ab-eval.md) | draft | dsh --profile headless で reasoningEffort を変えた 3 条件を逐次実測し、既存デフォルト実測 2 行と比較する。effort 伝達に必要な llm-pi-ai の設定要件と dsh-config への推奨も記録する |
| [iceman-contributor-free の invalid Responses continuation 切り分け](2026-12-12-iceman-dsh-compat-check.md) | draft | reasoning_details の index 飛びが 400 を招くことを送信ペイロードの再送実験で特定し、openai-responses 経路では 3 連続ツール呼び出しが成功することを実測する |
| [Iceman Contributor Free（Responses 経路）の親エージェント実測（タスク A〜C）](2026-12-12-iceman-responses-abc-eval.md) | draft | opencode-go-responses 経路へ移した iceman-contributor-free で pricing-core 918cb5b のタスク A〜C を逐次実測し、旧 completions 経路の中断行を補完する |
| [dsh 直結 6 モデルの親エージェント実測（タスク A〜C）](2026-12-12-parent-agent-abc-eval-dsh-6models.md) | draft | OpenCode Console 認証を dsh から直接使い、6 モデルを 1 本ずつ逐次実行してトークン・キャッシュヒット率・要件達成・停止判定を実測し、既存 OpenCode 実行との差分を記録する |
| [Muse Ember 1.1 と DeepSeek-V4.1-Flash-1017 の親エージェント実測（タスク A〜C）](2026-12-12-parent-agent-abc-eval.md) | draft | 隔離 worktree 2 本で各モデル単体にタスク A〜C を逐次実行し、トークン・キャッシュヒット率・要件達成数・停止判定を実測した結果 |
| [エージェント品質ゲートと rule/skill eval の環境適用](2026-12-09-agent-quality-gate-eval.md) | draft | software factory 投稿を deterministic gate と eval プロトコルへ変換し、1 repo で検証した結果 |
| [ハーネス全体の構造とフロー](2026-12-08-harness-architecture.md) | approved | DSH・opencode・agy を中心としたハーネスの構成、実行フロー、依存関係、バックアップの全体図 |
| [Muse を使い倒す基盤の構築結果](2026-12-06-muse-knowledge-base.md) | approved | X リンク 96 件の分類、muse-hub の作成、Muse 自身による選定と、そこから判明した事項 |
| [DSH の Tailscale 脱却設計](2026-12-02-dsh-tailscale-exit-design.md) | draft | Tailscale serve 前提の DSH 公開構成を、IPv6 直公開・Cloudflare Tunnel・無料トンネルの3系統で脱却する設計、設定差分、移行手順、受入基準 |
| [DSH 公開を 0 円で行うための無料サービス調査](2026-12-02-free-service-options-for-dsh-exposure.md) | draft | Tailscale なし・IPv4 のみのクライアントから DSH に到達するため、無料トンネル・無料サブドメイン・無料 VPS・無料 TLS を比較し、0 円で成立する構成と隠れコストを整理した調査報告 |
| [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md) | draft | antigravity / deepai / zcode / opencode / dsh / qoder / cursor の設定移行を容易化する共通正本・アダプタ構成と runbook の設計提案 |
| [DSH の TUI 核・Zed ACP・Web 2 インスタンス統合の影響範囲調査](2026-11-29-dsh-acp-tui-consolidation-impact.md) | draft | TUI 核 Web UI 仮説、Zed ACP で使える IDE 機能、dsh web 統合時の変更対象と受け入れ条件を出典付きで整理した調査報告 |
| [DSH の接続方式・Web/TUI の軽量性・スマホ接続の調査](2026-11-29-dsh-connection-architecture.md) | draft | DSH 0.2.3-alpha.2 の実行時構成と同梱資料を照合し、接続方式、TUI の有無と軽量性、スマホ接続可否を整理した調査報告 |
| [Home Assistant の SwitchBot / Echo 接続: 現状調査とセットアップ手順](2026-11-29-home-assistant-switchbot-echo-setup.md) | draft | 既存 HA 2026.10.4 の実測と並列調査で、SwitchBot と Echo の接続経路・前提条件・ブロッカーを整理した報告 |
| [PC と Bluetooth イヤホンの接続不安定・ユーザビリティ改善調査](2026-11-28-bluetooth-headphones-stability.md) | draft | 途切れ・片耳のみ接続・端末の取り合い・スマホ再生中の PC 接続不能について、ローカル実測と一次情報で原因を特定し優先度付きの改善手順を整理した報告 |
| [DSH プラグイン導入時のホットリロード調査](2026-11-28-dsh-plugin-hot-reload.md) | draft | DSH 0.2.2-rc.5 の web プロファイルを対象に、再起動・新規セッションなしでプラグインを反映させる仕組みと限界を、ローカル実測と一次情報で調査した報告 |
| [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md) | draft | 2026-11-27 時点のローカル環境実測と一次情報をもとに、DSH と OpenCode へ導入すべきプラグインを絞り込んだ調査報告 |
| [AIエージェント時代の秘密・機微情報管理のベストプラクティス調査](2026-11-24-ai-agent-secrets-management-best-practices.md) | draft | 2026年11月時点の一次情報をもとに、エージェント認証・動的シークレット・実行時制御・ローカル保管・規制要件を横断調査した |
| [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md) | draft | GTX 1660 SUPER 6GB / Turing sm_75 環境で、スパース・線形アテンション系モデルの速度、エージェント適性、コミュニティ派生のリスクを実測と一次情報で評価した。 |
| [個人リポジトリの依存・ライブラリ・言語バージョン最新性チェック](2026-11-23-personal-repos-dependency-freshness.md) | draft | `<current-account>` 配下 31 リポジトリ（オリジナル 27 + fork 4）のマニフェストを一次レジストリと照合し、更新候補と優先度を整理した |
| [シェル言語別 AI エージェント誤り率の実測](2026-11-23-shell-agent-mistake-rate.md) | approved | bash / zsh / nushell / dash の4シェルに15問ずつ出題し、隔離環境で誤り率を計測した |
| [AI利用制限契約の適正化に関する政策提言 レビューレポート](2026-11-09-ai-usage-restriction-policy-review.md) | draft | 政策提言案の事実記述を一次情報で検証し、論理・法制度・制度設計上の課題と修正案を優先度付きで整理したレビュー。 |
| [AI利用制限契約の適正化に関する政策提言 v2（レビュー反映改訂版）](2026-11-09-ai-usage-restriction-policy-v2.md) | draft | 原案とレビューを踏まえ、立法事実の明示、禁止理由の類型化、無効化対象の限定、既存制度との接続、ソフトロー先行の実装順序を組み込み、独立レビューの指摘も反映した政策提言の改訂版 |
| [AI利用制限契約の適正化に関する政策提言](2026-11-09-ai-usage-restriction-policy.md) | deprecated | 認定エンタープライズAIの標準利用を原則自由とし、合理的根拠のない利用禁止契約の無効化と、取引上の優越的地位を利用した制限の防止を提案する。 |
| [放送ニュース透明性制度 現段階フル版](2026-11-09-broadcast-news-transparency-governance.md) | draft | 放送報道の情報種別透明化制度案を検証可能なPoCへ移行するためのGovernance・Manifest・Trust・Cross-review設計の統合ドラフト |
| [AIデータセンターの水道直結型ワンススルー冷却・静音化構想](2026-11-09-data-center-once-through-cooling.md) | draft | 水道水を独立した熱輸送媒体として熱交換器に通し、下水道へ排出する方式について、熱収支・水量・配管・水道事業コスト・排水・騒音・制度設計を札幌市の公開データで検討する。 |
| [オープン教材・Markdown・GitHub・AI家庭教師による教育DX構想](2026-11-09-education-dx-open-textbook-ai-tutor.md) | draft | 既存標準とクラウドサービスを活用し、構造化教材を制作・配布・再利用してAI家庭教師に接続する構想の調査・設計レポート |
| [公共・非営利団体会計情報公開標準 v3（Requirements Draft WD 0.3）](2026-11-09-public-nonprofit-accounting-standard-v3-wd03.md) | draft | v2レビューからWD 0.3メタ仕様確定までの設計判断を統合した公共・非営利団体会計情報公開標準のフルドラフト |
| [会計情報公開標準 v2→v3（WD 0.3）差分評価](2026-11-09-public-nonprofit-accounting-v2-v3-diff.md) | draft | 公共・非営利団体会計情報公開標準の旧案 v2 から v3 WD 0.3 への変更を、章対応・新たな規範化・判断変更・後退点の観点で評価した差分評価レポート |
| [AgentRouter 無料枠の実態と日本語入力の回避策](2026-11-07-agentrouter-model-access.md) | review | AgentRouter のモデルアクセス・クォータ・日本語 content-blocked を実測し、コードポイント変換プラグインで恒久対策した調査報告 |
| [自宅 Linux の IPv6 有効化と外部到達性の評価](2026-11-06-ipv6-enablement-and-firewall.md) | review | `<router>` の RA によるグローバル IPv6 取得、ufw の IPv6 ルール整備、外部到達性テストの結果と運用方針 |
| [自宅常駐サーバのセキュリティ監査（2026-11-04）](2026-11-04-home-server-security-audit.md) | draft | Linux 常駐サーバの外部公開ポート・認証・権限・更新状況を実測し、優先度付きの対策を整理した監査報告 |
| [Apache HTTP Server 2.4.44 から 2.4.69 への破壊的変更調査報告](2026-10-30-apache-httpd-2-4-44-to-2-4-69-breaking-changes.md) | review | Apache HTTP Server 2.4.44 から 2.4.69 までの公式 CHANGES_2.4 を精査し、設定・プロトコル・ビルド要件の後方互換性を損なう変更を重要度別に分類して移行対応を整理した調査報告。 |
| [opencodego モデルルーティング調査報告: サブエージェント別割り当て](2026-10-25-opencodego-model-routing.md) | review | OpenCode Go 加入環境の全モデル候補をコスト・速度・精度・役割適正の4軸で評価し、サブエージェント5種とグローバルデフォルトのモデル割り当てを決定・適用した調査報告。 |
| [コンビニ電子レシート導入の実現可能性評価レポート](2026-10-19-e-receipt-feasibility-report.md) | draft | 大手コンビニ4チェーンのアプリ資産・データ骨格・法務要件を検証し、 紙レシート廃止に至る実装ロードマップを評価する技術報告書 |
<!-- okf-index:end -->
