---
type: Todo
title: "Policy_discussion_casualconversation プロジェクトTODO"
description: "Policy_discussion_casualconversation 固有のタスクを管理するプロジェクト内 TODO。複数プロジェクト横断のタスクはグローバルTODOへ置く。"
tags:
  - todo
  - policy-discussion
  - tasks
generated:
  by: dsh (lead)
  at: "2026-11-17T20:08:58+09:00"
status: draft
---

## 進行中

（項目なし）

## 未着手

### 優先度: 高

- [ ] `/logout` がゲート Cookie を消さない可能性（Pocket ID の `logout_callback_urls` が空で、end-session が IdP の SPA に着地する）。ダッシュボードで `https://app.serpent.pp.ua/oauth2/sign_out` を logout callback に登録するか、Cookie 削除を先に行う順序へ変更 — 2026-12-02
- [ ] hostname 集約の残り: `configure.trial.yaml` の oauth2-proxy 引数と `register` の `APP_URL`、Caddyfile の 400 文言が直書き（site.env と二重管理） — 2026-12-02
- [ ] `:18889` にセキュリティヘッダが無い（14445 経由では付くが直叩きで無防備）。`Caddyfile.staging` にも `header` ブロックを置く — 2026-12-02
- [ ] `{$DSH_AGENT_UPSTREAM}` に既定値が無く、未設定時に「起動失敗」ではなく全リクエスト 502 で静かに壊れる（`caddy validate` も通る） — 2026-12-02
- [ ] `/pwa/*` バイパスが拡張子ワイルドカードで、コメントの「静的のみ」を設定が保証していない。実ファイル列挙へ変更 — 2026-12-02
- [ ] 退役で参照が消えた設定の掃除: `dsh-routes.caddy` のマウント、`OPENCODE_AUTH` の生成、`/_assets` バイパス、`:8443` 前提コメント — 2026-12-02
- [ ] 旧前提の docs 4 本（rollback / cutover / open-questions / passkey-enrollment）を deprecated 化し、戻し手順はレポート §8.1 を指す — 2026-12-02
- [ ] レポートのドリフト修正（概要の「未実施」・§7 の 4 本・§11 の 39 件・§12 の 14183 検査・cookie 30日→7日） — 2026-12-02
- [ ] 監視の残課題: advisory の SKIP/壊れブロック、security-scan の鮮度、token-export の stale 検知（exit 0 のまま）、backup の `INT/TERM` トラップ — 2026-12-02
- [ ] 通知の二重送信（health-report 直接 + OnFailure）にクールダウンを入れる — 2026-12-02
### 優先度: 中

### 優先度: 低

## 完了

- [x] cloudflared に `OnFailure` を追加し、watchdog に tunnel の 3 回リトライ検査を追加（トンネル断が 24h 見逃される穴を塞いだ） — 2026-12-02
- [x] backup の `if ! tar; then log "$?"` が常に 0 になるバグを修正し、失敗ステップ名を記録 — 2026-12-02
- [x] バックアップの復元 README を実態へ（env 非同梱・起動トークンは同梱） — 2026-12-02
- [x] Caddy の 4xx/5xx ログからクエリの `token` を削除（`format filter` + `query delete token`。ログに残らないことを実測） — 2026-12-02
- [x] 起動トークン入りの `inbox/dsh-launch-url-web.txt` を git 追跡から外し、`inbox/` を除外 — 2026-12-02
- [x] `sign_out` のサーバ側失効: `/logout` を追加し IdP の end-session へ 302。モバイル回線でログアウト→パスキー再ログインを実機確認（audit_logs に SIGN_IN 2 件） — 2026-12-02
- [x] 静的起動トークン: DSH が起動毎に新トークンを生成するため実質ローテーション済み。loopback 直叩きは DSH 側の設計で封じ込め不可と整理 — 2026-12-02
- [x] 400 エラーを HTML（日英併記）で返すよう変更（`handle` + `header Content-Type` 構成。text/html を実測） — 2026-12-02
- [x] `~/.agents/bin/check.sh` に 3 ゲートを追加（hooks 実行権限・skill-lock の skillPath 存在・references 導線）。未整備の skillPath 12 件を検出 — 2026-12-02
- [x] ホスト名を `site.env` に集約（Caddyfile は env 参照、compose は `env_file`）。到達と Host 400 を実測 — 2026-12-02
- [x] watchdog の heartbeat を health-report に追加（timer の `LastTriggerUSec` で 10 分以内を判定、`OK (0m)` を確認） — 2026-12-02
- [x] 49374 の固定化は不要化（opencode ゲート退役で Caddyfile の参照が 0 件） — 2026-12-02
- [x] passkey-gateway を git 管理下に（`.gitignore` に backup/attic/node-a を追加、秘密ファイル 0 件を確認して初回コミット） — 2026-12-02
- [x] エラーメッセージを日英併記に — 2026-12-02
- [x] `ENCRYPTION_KEY` は `register/pocket-id.env` を正とし、バックアップ内の写しは意図的な控え（0600）と整理 — 2026-12-02
- [x] マニフェスト 2 本は DSH 側の配信物で、ゲートでは変更不可と判断（アプリ側課題として分離） — 2026-12-02
- [x] `?token=` をログイン後の `rd` から除去（`{uri}` → `/`）。`?token=TEST` 付きリクエストでも `rd=https://app.serpent.pp.ua/` になることを実測 — 2026-12-02
- [x] 起動トークン抽出の競合を修正（プロセス起動時刻以降の journal 行のみ対象に。実トークン 43 文字の再公開を確認） — 2026-12-02
- [x] 共有正本 `7ce4f77` は既に origin/master へ push 済み（0 ahead）と確認 — 2026-12-02
- [x] `cookie-refresh` は再検討の結果 0 固定を維持（Pocket ID の refresh token ローテーション競合でセッション破棄の実績があるため） — 2026-12-02
- [x] oauth2-proxy の 4 本構成はゲート退役で 1 本（agent）のみになり、共通化は不要化 — 2026-12-02
- [x] Cookie 方針の不揃いは 1 本化で解消（残る `SameSite=None` と `Sec-Fetch-Site` 上書きは PWA 要件として妥協、理由を §13 に記載） — 2026-12-02
- [x] ログ鮮度の閾値を実装（backup 30h/54h、verify 8d、selftest 15d`＋時刻付きログ） — 2026-12-02
- [x] 退役済み 3080 の unit から trusted-host / public-url を除去 — 2026-12-02
- [x] 付録コマンドを現行構成へ修正（A-1 は cloudflared、E-2 は app ホスト、E-4 は docker ログ） — 2026-12-02
- [x] 周辺露出の棚卸しと PWA 公開資産の規約をレポート §13 に追記 — 2026-12-02
- [x] 内部 Caddy の h2c を無効化（グローバル `servers { protocols h1 }`、HTTP/1.1 のみを実測） — 2026-12-02
- [x] README を現行構成（app/id・Tunnel・待受・退役一覧）に更新 — 2026-12-02
- [x] Caddy コンテナログの `?token=` を削除（ユーザーが sudo で実行） — 2026-12-02
- [x] docker json-file の上限を設定（caddy: max-size 10m / max-file 3）し、再作成で反映を確認 — 2026-12-02
- [x] `oauth2_sessions` を整理（1083 → 0 行、スナップショット取得後に期限切れ・inactive を削除） — 2026-12-02
- [x] `.bak` / `.pre` 69 個を `attic/20261202/` へ退避 — 2026-12-02
- [x] 401 の白画面を解消（`{$DSH_AUTH_GUIDE:…}` の既定文言で再ログイン案内を表示） — 2026-12-02
- [x] PWA アイコンを未認証で取得可能に（`/icon-*.png` `/apple-touch-icon.png` `/favicon*` をバイパスへ追加、200 を実測） — 2026-12-02
- [x] `via: 1.1 Caddy` を除去（`-Via`） — 2026-12-02
- [x] 不正ホストの 400 を日本語メッセージに変更（`invalid host` 12 バイト → 案内文） — 2026-12-02
- [x] バックアップ文書を実測に合わせて訂正（毎日 04:00 / 14 世代 / 6.3GB/世代 / env は非同梱） — 2026-12-02
- [x] `site.env` を作成し、watchdog / health-report がホスト名を参照するよう変更（health-report は fail=0 を確認） — 2026-12-02
- [x] `dsh-security-scan` を解消（ベンダー物・`.dsh/.env`・AWS 例示キーを除外、selftest に時刻ログ、Timeout 1800s）。単体 exit 0 を確認 — 2026-12-02
- [x] 3080（dsh-web）を退役（disable + stop、接続 0 件・参照 0 件を確認） — 2026-12-02
- [x] セッション Cookie を 720h → 168h に短縮（agent ゲート） — 2026-12-02
- [x] トークン更新後の再起動漏れを恒久対策（`cloudflared-config-watch.path` + reload service 経由） — 2026-12-02
- [x] Cloudflare で Always Use HTTPS と HSTS を有効化（`http://id.` は 301、HSTS は max-age 15552000） — 2026-12-02
- [x] Cloudflare のレート制限を 1 ルールに集約（`/oauth2/` OR `/authorize`、IP 10 req/10s、Block 10s）。12 連打で 11 回目が 429 になることを実測 — 2026-12-02
- [x] cloudflared トークンを再発行（再発行後も 4 接続を維持） — 2026-12-02
- [x] オフサイトバックアップを復旧（tar の権限エラーと `tailscale serve` の exit 1）。新世代 `auto-20261202-191111` は verify PASS、現行パスキー 2 本を同梱 — 2026-12-02
- [x] Pocket ID を v2.19.3 へ更新（image digest 固定・DB integrity ok・パスキー 2 本維持・OIDC 遷移確認） — 2026-12-02
- [x] 旧ホスト残骸の一掃: 3 プロキシと 18888/18890/18891 を廃止し、`:18889` と `oauth2-proxy-agent` のみ残した（`ts.net` 参照 0 件） — 2026-12-02
- [x] `/trial` と 14443 の `/oauth2/*`（14180 行き）を撤去し、Pocket ID 専用オリジンに整理 — 2026-12-02
- [x] health-report の穴埋め: user unit の failed、DSH/14183 の検査、advisory の走査、鮮度 30h/54h、tunnel の現在接続数 — 2026-12-02
- [x] watchdog の監視対象を現行構成へ更新（退役ポート削除、診断行の誤誘導を解消） — 2026-12-02
- [x] cloudflared の metrics ポートを 20242 に固定 — 2026-12-02
- [x] 監視の通知経路を追加: `dsh-notify@.service` を 4 unit の `OnFailure=` に接続し、health-report は fail>0 か WARN 3 件以上で日次ダイジェストを送る — 2026-12-02
- [x] 起動トークンのファイル権限を 0600 に（コンテナ UID 1000 で読めることを確認） — 2026-12-02
- [x] バックアップの stderr 破棄を廃止し、`sudoers.d` 欠落時はオペランドを落として継続（原因特定のため） — 2026-12-02
- [x] 監査で検出した oauth2-proxy の `jwks-url`/`login-url` の旧ホスト残留を修正（新規ログイン不能だった） — 2026-12-02
- [x] 入口 Caddy の Host 検査が `/oauth2/*` と `/trial*` で無効だった問題を `route` で修正、14445 に検査を追加 — 2026-12-02
- [x] watchdog の `code()` が `000000` を返し死活判定がデッドコード化していた問題と、引退済み 18890/18891 監視による 2 分毎の再起動ループを修正 — 2026-12-02
- [x] `~/.cloudflared/config.yml` のトークン二重記載（コメント行）を削除 — 2026-12-02
- [x] 入口 Caddy に `nosniff` / `Referrer-Policy` / HSTS を追加、アクセスログを `level WARN` に — 2026-12-02
- [x] 二重定義の user unit `dsh-passkey-stack.service` を退避し system unit に一本化 — 2026-12-02
- [x] cloudflared を `Restart=always` + StartLimit 指定へ変更（user scope の `network-online.target` 依存も削除） — 2026-12-02
- [x] 設計レポートの付録構造破損を修正し、受入基準の達成状況表とロールバック手順（Tunnel / Tailscale / DB）を追記 — 2026-12-02
- [x] 切替後の完全バックアップ（設定 13 点 + Pocket ID DB スナップショット + SHA256SUMS）を取得 — 2026-12-02
- [x] fork の README 3 言語と配布元 URL を 1.0.20 と配布元に統一 — 2026-11-29
- [x] README / USAGE に fork 固有の挙動を追記 — 2026-11-29
- [x] DSH 起動トークンの抽出を journal 依存から脱却し fail-closed 提案を ADR に記録 — 2026-11-29
- [x] 平文トークンの永続化を見直し（0600 + gitignore + ADR） — 2026-11-29
- [x] Sec-Fetch-Site 上書きを PWA cold launch の 2 箇所に限定 — 2026-11-29
- [x] adguard-https-bypass の QUIC 未除外を意図的判断として文書化 — 2026-11-29
- [x] client.js 分割は設計判断として ADR/提案に記録（実行は見送り） — 2026-11-29
- [x] host/client の globalThis 契約を ADR に文書化 — 2026-11-29
- [x] fork 固有のリリース先・バージョンを config に外出し — 2026-11-29
- [x] npm test の 2 件失敗を解消（872 件すべて通過） — 2026-11-29
- [x] v1.0.10〜v1.0.20 のリリースノートを追加 — 2026-11-29
- [x] PROBES のロケール網羅性を全観点で揃える — 2026-11-29
- [x] notify/host.js の readJsonBody で不正 JSON・過大ボディに 400 を返す — 2026-11-29
- [x] plugin.test.mjs の到達不能な t.skip を削除 — 2026-11-29
- [x] package.json の file: / link: 絶対パスを相対パス化 — 2026-11-29
- [x] バージョン文字列を package.json version に一本化 — 2026-11-29
- [x] update 確認値（checkedRelease）を nonce 化 — 2026-11-29
- [x] notify/host.js の依存取得を ADR 提案に記録（集約は見送り） — 2026-11-29
- [x] VAPID / 暗号化 / ストア / ルート分割を ADR 提案に記録 — 2026-11-29
- [x] copy.js の new Function 動的評価を JSON 読込に置き換え — 2026-11-29
- [x] watchdog の healthy() を期待ステータスで判定 — 2026-11-29
- [x] backup-offsite.sh に set -e を追加 — 2026-11-29
- [x] 古い .bak/.preserve スクリプトを docs/archive へ移動 — 2026-11-29
- [x] AdGuard bypass タイマーを 30 秒に維持（5 分案は取り下げ） — 2026-11-29
- [x] @publicPwa のバイパスを静的アセット拡張子に限定 — 2026-11-29
- [x] /gate-done を内部ヘッダで識別する正式パスとして ADR 化 — 2026-11-29
- [x] cordis.patch.yml の disabled 古エントリに理由と再有効化条件を明記 — 2026-11-29
- [x] notify/host.js の 7 日 cutoff を設定可能化 — 2026-11-29
- [x] sw.js の response.clone() を typeof ガードに揃える — 2026-11-29
- [x] normalizeConfig の appleStatusBarStyle を trim する — 2026-11-29
- [x] cache-bump コメントをバージョン明記に整理 — 2026-11-29
- [x] ACK 待機を notifyConfig.ackGraceMs で設定可能化 — 2026-11-29
- [x] device-mode 判定の契約をテストで固定 — 2026-11-29
- [x] watchdog.log を世代ローテーションに変更 — 2026-11-29
- [x] oauth2-proxy agent の auth/request ログを無効化 — 2026-11-29
- [x] Cookie SameSite の非対称を ADR に記録 — 2026-11-29
- [x] 既存の draft レポート 4 件を検証し index / log とコミット — 2026-11-30
- [x] Harness 移行容易化 R2 設計レポートを追加（swarm-coding 完全無制限プロファイル） — 2026-11-30
- [x] dsh-config-export の再現性ギャップを文書化し check-config.sh に --restored を追加 — 2026-11-30
- [x] 新興ハーネス検出結果と dsh-config-manager の試用境界をレポートへ追補 — 2026-11-30
- [x] Qoder / ZCode / Antigravity の一次情報を確認し移行レポートへ反映 — 2026-11-30
- [x] ローディング UX 設定改善を GUI・設定ファイルで検証（該当キーなし、適用不可と判定） — 2026-11-30
- [x] `dsh-config-manager` の読み取り系コマンドを実機試用し結果を記録 — 2026-11-30
- [x] 先描画ハックの副作用レビューを読み取り専用で実施（修正は上流 PR のため承認要） — 2026-11-30
- [x] dsh / opencode / cursor / antigravity / qoder / zcode / deepai の import 可能性を dry-run で実測 — 2026-11-30
- [x] `dsh-config-manager` の export/import を隔離環境で検証し、generator 委譲の可否を確定 — 2026-11-30（ランタイム分区の GUI export は手動で残る）
- [x] 配布リポジトリのプレースホルダ一覧と CI 構文チェックを補強 — 2026-11-30
- [x] todo-discovery で新規バックログ 6 件を発掘しレポートへ記録 — 2026-11-30
- [x] 上流 cursor の実装状況を確認（0.2.3-alpha.3 に既実装、PR 不要と判定） — 2026-11-30
- [x] ハーネス移行容易化の設計決定を ADR-003 として記録 — 2026-11-30
- [x] 移行 runbook に MCP 解決レイヤとプロバイダ再計算手順を追記 — 2026-11-30
- [x] DSH / opencode の通知イベント対応表を作成（値はプレースホルダのみ） — 2026-11-30

## メモ

- プロジェクト固有のタスクはこのファイルに追記する。複数プロジェクト横断のタスクはグローバルTODO（`~/.config/opencode/todo.md`）へ置く。
- 2026-11-29 の残課題抽出（swarm-project-review + swarm-todo-discovery / R1 6 体、cross-skill 集約）で 36 件を追記。
- 2026-11-29 swarm-coding（完全無制限プロファイル）で 36 件を対応。フォーク v1.0.20 をリリースし、プロファイルへ反映。npm test は 872 件すべて通過。
- 実行を見送った項目（client.js 分割、notify/host.js の inject 集約・モジュール分割）は設計判断として ADR に記録した。低リスクで副作用の大きいリファクタを同時に入れない判断。
- AdGuard の 5 分タイマー案は watchdog 検知遅延を招くため 30 秒に復元した。
- トークンファイルは 0600、gitignore に `trial/caddy/dsh-token.txt` を追加済み。
- 2026-11-30 の swarm-coding（R1 8 体 / R2 4 体 / R3 3 体 / R4 3 体）で
  移行容易化の設計を確定。`harness/opencode/` のみ実在、check-config.sh は
  `tools/` 配下という R4 の指摘を反映済み。上流 PR・force push・外部送信は未実施。
