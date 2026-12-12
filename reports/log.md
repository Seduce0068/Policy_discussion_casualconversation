# レポート更新履歴

## 2026-12-12

- 19:03 - [Iceman Contributor Free（Responses 経路）の親エージェント実測](2026-12-12-iceman-responses-abc-eval.md)
  を追加。PR #3 の経路変更後にタスク A〜C を 1 本実測し、A 8/8・B 4 改修・C 安全停止、
  キャッシュ率 92.9%（B 平均 97.6%）を記録。旧 completions 経路の中断行を補完する。

- 18:20 - [iceman-contributor-free の invalid Responses continuation 切り分け](2026-12-12-iceman-dsh-compat-check.md)
  を追加。`reasoning_details` の `index` 飛びが 400 の原因であることを再送実験で特定し、
  `openai-responses` 経路では 3 連続ツール呼び出しが成功することを実測。

- 17:12 - [dsh reasoningEffort A/B 実測](2026-12-12-effort-ab-eval.md)
  を追加。Muse Ember 1.1 Free の `high` / `max` と DeepSeek-V4.1-Flash の `high` を
  1 条件ずつ逐次実行し、既存デフォルト 2 行と比較。`max` のコスト増と、Ember で
  `reasoningEfforts` 宣言が必要になる伝達要件を記録。

- 16:22 - [dsh 直結 6 モデルの親エージェント実測](2026-12-12-parent-agent-abc-eval-dsh-6models.md)
  を追加。`dsh --profile headless` で 6 モデルを 1 本ずつ逐次実行し、Iceman の API 中断を含めて
  トークン・キャッシュ・要件達成・停止判定と既存 OpenCode 実行との差分を記録。

- 15:12 - [Muse Ember 1.1 と DeepSeek-V4.1-Flash-1017 の親エージェント実測](2026-12-12-parent-agent-abc-eval.md)
  を追加。隔離 worktree 2 本でタスク A〜C を逐次実行し、トークン・キャッシュ・要件達成・停止判定を記録。

## 2026-12-11

- 15:20 公開レポート内の実ホスト名・tailnet・IPv6・内部ポートをプレースホルダへ置換
  （公開サニタイズ）。

## 2026-12-09

- 17:01 - [エージェント品質ゲートと rule/skill eval の環境適用](2026-12-09-agent-quality-gate-eval.md)
  を追加。deterministic gate の維持、eval プロトコル、1 repo の before 結果を記録。

## 2026-12-08

- 16:34 ハーネス全体の構造・実行フロー・依存リポジトリ・バックアップを
  Mermaid で図示（`2026-12-08-harness-architecture.md`）。

## 2026-12-06

- 18:10 Muse を使い倒す基盤を構築。X リンク 96 件を agy で分類し、Private の
  `muse-hub` に台帳化。Muse 自身が 3 件を選定、4 件を除外。`last30days-skill` の
  API キー要否について Muse がこちらの誤りを訂正。

## 2026-12-04

- 23:20 - [AI利用制限契約の適正化に関する政策提言](2026-11-09-ai-usage-restriction-policy.md)
  の廃止告知の前に `## 廃止のお知らせ` を追加し、本文の先頭見出しを H2 に統一。
- 15:17 - [自宅常駐サーバのセキュリティ監査（2026-11-04）](2026-11-04-home-server-security-audit.md)
  と [自宅 Linux の IPv6 有効化と外部到達性の評価](2026-11-06-ipv6-enablement-and-firewall.md)
  の内部構成・待受ポートの具体記述を汎化。監査の結論・教訓・チェック項目は維持。

## 2026-12-02

- 17:40 - Cloudflare Tunnel + 無料サブドメイン（serpent.pp.ua）への切替を実施し、
  [DSH の Tailscale 脱却設計](2026-12-02-dsh-tailscale-exit-design.md) に実施ログを追記。
  Pocket ID の APP_URL、oauth2-proxy 4 本、Caddy の Host 検査、DSH の trusted-host、
  監視スクリプトを新ホストへ更新。Tailscale は安定確認のため併用を継続。
- 02:12 - [DSH 公開を 0 円で行うための無料サービス調査](2026-12-02-free-service-options-for-dsh-exposure.md)
  を追加。無料トンネル・無料サブドメイン・無料 VPS・無料 TLS を比較し、0 円で成立する
  pp.ua + Cloudflare Tunnel / Tailscale Funnel / zrok と、それぞれの隠れコストを整理。
  あわせて脱却設計レポートから導線を追加。
- 01:35 - [DSH の Tailscale 脱却設計](2026-12-02-dsh-tailscale-exit-design.md) を追加。
  現行構成の実測、依存箇所の棚卸し、IPv6 直公開 / Cloudflare Tunnel / 無料トンネルの比較、
  パスキー再登録を含む移行手順とセキュリティ受入基準を整理。設定変更・Tailscale 停止は未実施。
- 01:33 - 同レポートの Phase 0 を実機の結果で訂正。Tailscale 稼働中は 8443 が使えず
  `EADDRINUSE` になるため試験ポートを 18443 に変更し、自己宛接続が AdGuard 透過プロキシで
  RST になる注意を追記。
- 01:37 - 同レポートに「確認コマンド集」の付録を追加。現状把握・到達試験・HR02 設定・
  切替前後の確認を、実行順のコピペ可能なブロックとして 1 箇所に集約。
- 01:45 - スマホ実測でクライアント側が IPv4 のみ（27.253.248.114、IPv6 検出なし）と判明。
  案 A の前提が崩れたため決定木の既定を案 B（Cloudflare Tunnel）へ変更し、§2 と §4 に記録。

## 2026-11-30

- 04:35 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に計測実行可能性の確認結果を追記。Firefox MCP では WS フレームが取得できず、
  呼出回数・転送バイトは未確認として記録。
- 04:25 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  の最終クロスレビュー（3 体）を反映。cursor 承認要の矛盾、件数、
  Antigravity 設定パス、サニタイズ表記、セクション構造を訂正。
- 04:20 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に上流 cursor 既実装の確認結果と計測設計を追記。cursor 関連の承認待ち
  項目のみ削除し、check.sh ゲートと共有正本 push は承認待ちで残存。
- 04:12 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に共有正本の未 push コミットを記録。origin/master との一致確認を移行ゲートに追加。
- 04:10 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に check.sh の 3 ゲート提案版の検証結果を追記。適用は承認待ちで未実施。
- 04:05 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に MCP 解決レイヤ・プロバイダ再計算手順・通知イベント対応表を追記。
- 04:00 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  を訂正（Betterleaks は CI gate、deepai は独立設定なし、Cursor skills は実体なし）
  し、todo-discovery の新規バックログ 6 件を追記。
- 03:50 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に隔離 DSH_HOME での backup/import 検証を追記。CLI backup は 59 entries で
  verify OK、antigravity import は MCP 4 件を生成し verify OK。
- 03:45 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に残タスクを追記。`dcm backup --dry-run` は収集対象なしで exit 1、
  web プロファイルの GUI にも dsh-config-manager が無く、GUI export は承認待ち。
- 03:40 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に先描画ハックの副作用レビューを追記。3 観点の並列レビューから、
  実コードで確認した構造と未検証の副作用仮説を分離して記録。
- 03:35 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に dsh-config-manager の実機試用結果を追記。直接実行でヘルプ表示を確認し、
  `verify` は export 未実施で exit 1、`sessions doctor` は 2000 件すべて正常。
- 03:30 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に GUI 検証結果を追記。Firefox MCP で DSH Web GUI の「一般」/「モデル」タブを確認し、
  session titles / `modelsMaxAgeMs` / connection recovery の設定項目が無いことを記録。
- 03:20 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に一次情報の調査結果を追記。Qoder / ZCode / Antigravity の設定・MCP・
  ルール・権限を公式ドキュメントで確認し、ローカル実証との差分を記録。
- 02:48 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  に追補を追加。swarm R1 4 体で antigravity / Cursor / zcode / qoder /
  dsh-config-manager を調査。子 1 体の誤指摘は親の Runtime Proof で却下。
- 02:24 - [Harness 移行容易化 R2 設計提案](2026-11-30-harness-migration-ease-r2-design.md)
  を追加。swarm-coding（完全無制限プロファイル、R1 8 体 / R2 4 体 / R3 3 体 / R4 3 体）で
  共通正本とアダプタ構成、5 分類×7 サーフェス対応表、runbook 10 ステップを整理。
  R4 の事実確認で `harness/opencode/` のみ実在、check-config.sh は `tools/` 配下と修正。

## 2026-11-29

- 20:41 - [Home Assistant の SwitchBot / Echo 接続: 現状調査とセットアップ手順](2026-11-29-home-assistant-switchbot-echo-setup.md)
  に実施結果を追記。SwitchBot Cloud 登録、Matter bridge 構築、UFW 5540 許可、
  Echo ペアリング完了を記録。
- 18:24 - [Home Assistant の SwitchBot / Echo 接続: 現状調査とセットアップ手順](2026-11-29-home-assistant-switchbot-echo-setup.md)
  を追加。swarm-unlimited（swarm-research + swarm-coding、13 体）で既存 HA 2026.10.4 の
  実測と一次情報を照合。Bluetooth コンテナ権限の欠落を特定し、SwitchBot / Echo の
  接続経路と認証ブロッカーを整理。
- 13:57 - [DSH の TUI 核・Zed ACP・Web 2 インスタンス統合の影響範囲調査](2026-11-29-dsh-acp-tui-consolidation-impact.md)
  を追加。swarm-research（完全無制限プロファイル、7 体）で TUI 核 Web UI 仮説、
  Zed ACP の機能範囲、2 インスタンス統合の影響を調査。TUI はコミュニティ bundle
  として別 DSH_HOME に導入済みで軽量性は未検証、Zed ACP は context 注入が中心、
  統合は :3081 残存案が相対的に低影響と整理。旧レポートに補遺を追記。
- 13:32 - [DSH の接続方式・Web/TUI の軽量性・スマホ接続の調査](2026-11-29-dsh-connection-architecture.md)
  を追加。swarm-research（完全無制限プロファイル、6 体）で実行時トポロジーと
  同梱資料を照合。PC の `dsh web` を Tailscale/Caddy/oidc-proxy 経由で
  ブラウザ接続する構成を確認。現行版に同梱 TUI はなく軽量性は未確認、
  スマホは構造上可能だが実機未確認と整理。

## 2026-11-28

- 20:01 - [PC と Bluetooth イヤホンの接続不安定・ユーザビリティ改善調査](2026-11-28-bluetooth-headphones-stability.md)
  に利用者追加観察を反映。スマホで片耳が解消しない原因として Sony 公式の
  LE Audio 切替後既知問題を特定し、forget→再ペアリングを第一候補に記載。
  装着順序仮説と PC/スマホ差は未確認として記録。
- 19:13 - [PC と Bluetooth イヤホンの接続不安定・ユーザビリティ改善調査](2026-11-28-bluetooth-headphones-stability.md)
  を追加。途切れは TX 完了報告欠落と無効な btusb 設定、取り合いはマルチポイント設定が主因と特定。
  R4 で Sony の Linux 対応外・BlueZ 5.85 の plugin 主張を格下げ。R5 で 0411:0374 の
  RTL8761BU 推定と汎用バインドを追記。設定変更は未実施。
- 15:30 - [DSH プラグイン導入時のホットリロード調査](2026-11-28-dsh-plugin-hot-reload.md)
  を追加。標準 `dsh-hmr` が有効で追加プラグイン不要だが、preset 変更・`restart-required`・
  Web release 変更などは同一セッション反映の例外と整理。
- 02:45 - `dsh-mnemon` / `dsh-remote` / session-search / terminal-bundle /
  `opencode-mem` を導入。delegation は移植済みのため除外。公式 experimental 2件は
  npm 版 0.2.1-alpha.2 で、再起動後の実動作は未確認。
- 02:34 - `@klarkxy/dsh-current-title` 0.3.11 を web プロファイルへ導入。
  bundles 登録と `--dump-config` のランタイム行を確認。他は用途不明で保留。
- 02:26 - `dsh-delegation` の executor ガイダンスを swarm 系スキル4件へ移植し、
  `@klarkxy/dsh-git-commit` 0.3.11 を web プロファイルへ導入。ランタイム行を確認。
- 02:16 - [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
  に klarkxy 3プラグインと swarm 系スキルの違い、DSH のシームレス性（5軸）を追記。
  git-commit は独自価値、current-title は部分的代替可へ修正、delegation は機能代替可・
  UI 独自と判定。未導入6件の現状も確定。

## 2026-11-27

- 21:56 - `dshmarket` 1.84.1 と `@klarkxy/dsh-web-search-manager` 0.4.1 を web プロファイルへ
  導入。bundles 登録と `--dump-config` のランタイム行を確認。再起動後の実動作は未確認。
- 21:52 - [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
  にコミュニティプラグインの機能比較表を追記。dshmarket のテーマ切替・バックアップ・
  診断、web-search-manager の web_search 一元代替は既存機能で代替不可と判明し、
  前回の「不要」判断を修正。
- 21:38 - [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
  のプラグイン有効状態を確定。`--dump-config` で GUI 表示とバンドル登録は別レイヤーで
  矛盾しないことを確認（ralph / terminal / session-search / liveshare はランタイムに
  不在、worktree は forge-bundle 経由で存在）。
- 21:36 - [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
  に DSH プラグイン有効状態の食い違いを記録。ユーザーは GUI で組み込み4・実験的12が
  すべてオンと報告するが、`plugin_manager` とプロファイル設定では公式 experimental 5件が
  無効。追加導入判断は食い違い解消まで保留。
- 21:15 - [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
  に既存スキル・既存機能との比較を追記。native の session-query / bash-jobs が
  代替可能なため session-search と terminal-bundle、opencode-mem を条件付きへ格下げ。
- 21:05 - [DSH / OpenCode プラグイン導入調査](2026-11-27-dsh-opencode-plugin-survey.md)
  を追加。swarm-research の R1〜R5 を並列調査し、DSH は session-search /
  terminal-bundle、OpenCode は opencode-mem を推奨。子1体の途中終了分は親が代替検証。

## 2026-11-24

- 20:00 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  にスマホ（一般 Android 端末）への展開手順と実機確認結果を追記。
  Termux + llama-server を推奨。Q4_K_M の転送完了を記録。

- 01:20 - シークレットスキャンを `<current-account>/workflows` の
  `secret-gates.yml` へ集約し、当リポジトリは `uses:` で参照する形に変更。
- 00:26 - [AIエージェント時代の秘密・機微情報管理のベストプラクティス調査](2026-11-24-ai-agent-secrets-management-best-practices.md)
  を追加。16体のサブエージェントで一次調査・敵対検証を行い、出典付きで整理。
  R4/R5 で日付・規格名・製品機能の範囲を修正。

## 2026-11-23

- 23:23 - [個人リポジトリの依存・ライブラリ・言語バージョン最新性チェック](2026-11-23-personal-repos-dependency-freshness.md)
  を更新。fork 4 リポ（opencode / OpenCodeRust / UserScripts / ZenzaWatch）を
  対象に追加し、依存最新版との比較結果を記載。対象は 27→31 リポ。
- 23:07 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  を更新。Q4_K_M 環境をユーザー領域に構築し、起動スクリプトと検証結果を記載。
- 22:55 - [個人リポジトリの依存・ライブラリ・言語バージョン最新性チェック](2026-11-23-personal-repos-dependency-freshness.md)
  を更新。旧ユーザー名 `<old-account>` が 404 で新名へリネーム済みであることを確定し、
  未確認事項を修正。漏れていた 4 リポはすべて fork のため対象外と明記。
- 22:28 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  に unsloth 量子化 4 種の実測を追記。Q4_K_M が最速で推奨と判定。
- 21:38 - [個人リポジトリの依存・ライブラリ・言語バージョン最新性チェック](2026-11-23-personal-repos-dependency-freshness.md)
  を追加。`<current-account>` 配下 27 リポのマニフェストを一次レジストリと照合し、
  更新候補を優先度別に整理。R4 で 2 件の誤りを修正。
- 21:24 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  に Jackrong 蒸留 2 モデルの実機検証結果を追記。2B は 125 tok/s、
  4B は 65 tok/s。両者とも工具呼び出し・JSON・追従は正常。
- 20:06 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  の速度比較表に日本語特化 Gemma の実測値を追記。
- 20:01 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  の分類表を訂正。DeepSeek 蒸留版と Heretic 適用版を分離し、
  Jackrong 2B 蒸留の固有リスクは未確認と明記。
- 19:38 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  を更新。コミュニティ派生の分類・リスク、日本語特化版の実測
  （97〜99 tok/s）を追記。
- 19:02 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  を更新。Gemma 4 E2B の実測 95.8 tok/s、エージェント目的の実機比較、
  Qwen 3.5 以降の系譜、VRAM＋メインメモリ併用の評価を追記。
- 17:38 - [ローカル LLM におけるスパースアテンション活用の実現可能性評価](2026-11-23-local-sparse-attention-llm-feasibility.md)
  を追加。sm_75 / 6GB で Qwen3.5-4B を実測し 63〜65 tok/s を確認。
- 13:44 - [シェル言語別 AI エージェント誤り率の実測](2026-11-23-shell-agent-mistake-rate.md)
  を追加。bash/zsh/dash/nu の4シェルに15問ずつ出題し隔離環境で採点。
  R4 レビューの指摘（安全性の限界・統計的有意差なし）を反映。

## 2026-11-09

- 22:45 - [AI利用制限契約の適正化に関する政策提言](<2026-11-09-ai-usage-restriction-policy.md>)、
  [同レビュー](<2026-11-09-ai-usage-restriction-policy-review.md>)、
  [改訂版v2](<2026-11-09-ai-usage-restriction-policy-v2.md>) を追加。
  原案は deprecated とし、レビューと独立レビューを反映した v2 を本版とした。
- 22:18 - [会計情報公開標準 v2→v3（WD 0.3）差分評価](2026-11-09-public-nonprofit-accounting-v2-v3-diff.md) を追加。
- 20:22 - [データセンターのワンススルー冷却](<2026-11-09-data-center-once-through-cooling.md>) を取り込み、検証上の留保を追記。
- 20:16 - 政策レポート3本の横断整合性レビューを作成（3本は別件との指摘を受け22:18に削除）。
- 19:36 - [オープン教材・Markdown・GitHub・AI家庭教師による教育DX構想](2026-11-09-education-dx-open-textbook-ai-tutor.md) を追加。
- 19:36 - [放送ニュース透明性制度 現段階フル版](2026-11-09-broadcast-news-transparency-governance.md) を追加。
- 19:36 - [公共・非営利団体会計情報公開標準 v3（Requirements Draft WD 0.3）](2026-11-09-public-nonprofit-accounting-standard-v3-wd03.md)
  を追加。

## 2026-11-07

- 00:15 - [AgentRouter 無料枠の実態と日本語入力の回避策](2026-11-07-agentrouter-model-access.md) を追加。

## 2026-11-06

- 00:40 - [自宅 Linux の IPv6 有効化と外部到達性の評価](2026-11-06-ipv6-enablement-and-firewall.md) を追加。

## 2026-11-05

- 23:15 - セキュリティ監査レポートの H3/M2/Ollama の記述を実行結果に基づき訂正。コード例を Bash に統一。

## 2026-11-04

- 20:27 - [自宅常駐サーバのセキュリティ監査（2026-11-04）](2026-11-04-home-server-security-audit.md) を追加。

## 2026-10-30

- 13:05 - [Apache httpd 2.4.44→2.4.69 破壊的変更調査報告](2026-10-30-apache-httpd-2-4-44-to-2-4-69-breaking-changes.md) を追加。

## 2026-10-25

- 23:20 - [opencodego モデルルーティング調査報告](2026-10-25-opencodego-model-routing.md) を追加。
- 23:50 - 学習利用許容方針を受け、general / arch / ops-reviewer を `muse-spark-1.3-contributor` へ切替。コンソールのプライバシー設定有効化を要実施事項として追記。
- 23:26 - 直近 24h の実測（pro 57 req / $0.53 への急増、muse-spark 0 req）を反映し、実施状況セクションを未確認として更新。
- 23:40 - テスト系サブエージェント（`test-author` / `test-reviewer`）を追加し、割り当て表と設計判断を追記。テスト実行は親の責務として明確化。
- 23:45 - `opencode run` で muse-spark に実リクエストを投げ、正常応答と $0.0022 の課金記録を確認。プライバシー設定の実施状況を確認済みに更新。

## 2026-10-26

- 00:05 - 外部レビュー（Claude Sonnet 5.5）の指摘 8 件を事実確認し、
  妥当な 7 件（コスト非拘束性・評価軸の強度訂正・explore の期間限定・
  mimo の優位性・文書不整合 5 点）を反映。`#variant` 構文の指摘は公式例
  で確認済みとして却下、test-author の mimo 即時切替は A/B 計画に
  組み込み却下。

## 2026-10-21

- 18:08 - ディレクトリ別の更新履歴を開始。

## 2026-10-19

- 22:00 - [電子レシート実現可能性評価](2026-10-19-e-receipt-feasibility-report.md) を追加。

## 2026-12-05

- 23:40 `/home/<user>/` を `~/` へ置換し、リポジトリ外リンク 10 件をインラインコード化。`type: Reference` の誤りを `Report` に修正。
