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

- [ ] ハーネス設計 15 本の統合タスク（2026-12-05 棚卸し完了に基づく）
  - 完了: 棚卸し Note `notes/2026-12-05-harness-docs-consolidation.md`。
    重複 P1〜P10、検証済み不整合 V2〜V10、採用候補 9 件、保留 6 件。
    e76dc43 / ac2ba4a を push 済み。
  - 次の 3 タスク: (1) 保証レベル 5 段の共通定義文書の作成と 15 本の差し替え、
    (2) auto-mechanic O2/M2・family F4・feasibility 未確認節の修正（V8 / V9 / V10）、
    (3) オーケストレーター比較試験（親 / Gemini Task + Neon / Claude）。
    検証方法は棚卸し Note の「次に実行する 3 タスクと検証方法」を参照。
- [ ] **code ホストの認可境界が app と同じ**（同一 OIDC クライアント・同一 allowed-users・IdP セッション共用のため、app に入れる人は pairing コード 5 分だけで opencode＝ホスト実行面へ到達できる）。code 専用クライアントと allowed-users の分離が必要 — 根拠 `trial/compose.trial.yaml:28,63,92` / R3-DE02 / confirmed
- [ ] `system-all-update-boot.service` が 2026-11-22 の起動時に失敗したまま（最終再起動が 11-22 のため現在も同一起動内）。`sudo system-all-update` の再実行で解消できるか確認が必要 — 2026-12-02
- [ ] oauth2-proxy の OIDC discovery を loopback 化する案（`--skip-oidc-discovery` + JWKS を 127.0.0.1）は**ブラウザでのログイン確認ができるまで保留**（トンネル断でもゲートを起動できる利点がある） — 2026-12-02
### 優先度: 高

### 優先度: 中

### 優先度: 高

### 優先度: 中

- [ ] **保留（外部制約）**: CI 基盤が無く、selftest も絶対パス・外部ツリー・生きたサービス依存 — 根拠 `scripts/selftest.sh:4,16` / R3-TQ08 / confirmed
- [ ] `__Host-` Cookie 接頭辞の**ブラウザ確認待ち**（要件充足は実測済みだが、夜間に未検証の認証変更を残さないため安定状態へ戻した。試すときは `scripts/try-host-cookie.sh apply` → ログイン確認 → 失敗なら同 `revert`） — 2026-12-02
### 優先度: 高

### 優先度: 中

### 優先度: 低

## 完了

- [x] journal を 3.9G → 1.02G に削減（opencode の作業を実測で確認） — 2026-12-03
- [x] opencode の 502/リダイレクトループ修正を検証（`gate-reload.sh`・`gate-guard.sh`・`gate-events-watch.sh`・unit 3 点・incident 記録 2 本が存在、`verify-gate` PASS、`verify-all` は 6 回中 5 回 PASS） — 2026-12-03
- [x] 復元ドリル `scripts/restore-drill.sh` を追加（非破壊・必要ファイルの存在と env 非混入を検査）。`auto-20261202-234330` で `DRILL: PASS` — 2026-12-02
- [x] バックアップ実走で cloudflared バンドル（config.yml・unit 3 点・ingress.json・site.env）の同梱を確認。`auto-20261202-234330` が verify PASS — 2026-12-02
- [x] `SHA256SUMS` に cloudflared/ 配下を含めるよう修正（従来は 5 ファイルのみで未検証だった） — 2026-12-02
- [x] 未認証許可パスを全数検証（実在 6 種は 200 / 許可外 4 種は 302 を実測）。`/pwa/favicon.svg` は 404 だったため許可リストから除去し、E2E に全数検査を追加 — 2026-12-02
- [x] `/robots.txt` の 200 は Cloudflare の管理機能によるもので、DSH 由来ではないことを確認 — 2026-12-02
- [x] 外部操作が必要な 6 件を `docs/REMAINING-ACTIONS.md` に順序付きコマンド集として整理（INDEX から導線） — 2026-12-02
- [x] ログの秘密漏洩スキャン（ゲート/入口/oauth2 2 台/health・backup ログは 0 件。journal の `dsh web: ...?token=` は設計上の公開行、opencode ログの 1 件は無関係） — 2026-12-02
- [x] 秘密ファイルのパーミッション一斉点検（token/env/cloudflared 通知設定すべて 600）と監視への不変条件追加 — 2026-12-02
- [x] code 専用 OIDC クライアント分離の手順書（`docs/code-client-separation.md`）と切替スクリプト（`apply-code-client.sh`）を用意 — 2026-12-02
- [x] code ホストを 24h セッション化し、許可リストを `allowed-users-code.txt` に分離（0600・非追跡） — 2026-12-02
- [x] `:14446`（code）に `/logout`・`/logged-out`・cross-site ガードを移植（logout=302 / logged-out=200 / 画像経由=403 を実測） — 2026-12-02
- [x] code ホストの認証後リダイレクトでパスを保持（`/auth/connect/abc123` が `rd` に残ることを実測） — 2026-12-02
- [x] code ホストのヘッダ衛生（`X-Auth-Request-*` の除去・XFF を `{client_ip}` に・`--whitelist-domain=${CODE_HOST}`） — 2026-12-02
- [x] E2E に code ホストのログアウト・パス保持検査を追加（`verify-gate.sh` PASS） — 2026-12-02
- [x] 文書の食い違い 8 件を修正（README 3 ホスト化・壊れたコードブロック・CURRENT-STATE の経路・DECISIONS D6 見出し・backup-restore の未対応欄・INDEX へ CURRENT-STATE 追加） — 2026-12-02
- [x] `scripts/doctor.sh`（回帰・静的検証・監視を 1 コマンドで実行）を追加し、「すべて正常」を確認 — 2026-12-02
- [x] `docs/CURRENT-STATE.md`（公開・ポート・運用コマンド・復旧・注意の 1 ページ要約）を作成し README からリンク — 2026-12-02
- [x] 依存の鮮度を確認（advisory-check: oauth2-proxy 7.15.6 / pocket-id 2.19.3 / caddy 2.11.9 がすべて最新・advisory なし） — 2026-12-02
- [x] 未使用イメージを削除（pocket-id v2.19.2 と dangling で 48.9MB 解放、残 16 イメージ） — 2026-12-02
- [x] 一斉検証が PASS（verify-gate / selftest / health fail=0 / watchdog exit=0） — 2026-12-02
- [x] 監査: 外部公開は 22/8123 のみ（DSH の LAN 系 unit は inactive）、`boot update` の陳腐化判定を追加 — 2026-12-02
- [x] 監査: compose の bind mount 元はすべて存在、token ファイルは 0600/44B、レート制限は 429 と回復を実測 — 2026-12-02
- [x] `OnFailure` 未設定だった 6 unit（advisory / backup-verify / github-inventory / plugin-update / update / web-agentrouter）に通知を追加 — 2026-12-02
- [x] エラー画面を整備（doctype・viewport・説明的 title・ホスト別リンク・英語の `lang=en` 分離）。実測で 3 入口とも正しいホストへ誘導 — 2026-12-02
- [x] バックアップ検証ドリルを実行（`auto-20261202-191111` が SHA256・tar 2 本・DB integrity すべて OK で PASS） — 2026-12-02
- [x] `docs/INDEX.md` に未収載 64 件を追加（123 文書すべて索引化、`doc links: NG=0`） — 2026-12-02
- [x] `scripts/test_token_export.py` を追加（正常値の更新・inode 不変・0600・短値/起動行なしで前値保持）。selftest が全 `test_*.py` を実行 — 2026-12-02
- [x] selftest の JSON/YAML 検査を `rglob` に変更（compose を対象化） — 2026-12-02
- [x] 上記 E2E に画像経由 403・リンク 302・`/logged-out` 200 を含めた — 2026-12-02
- [x] `scripts/verify-gate.sh` を新設（ホスト検査 4 入口・リダイレクト・ログアウト・ヘッダ・公開 3 ホスト）。selftest から実行し `RESULT: PASS` — 2026-12-02
- [x] `reverse_proxy` に `dial_timeout 5s` / `response_header_timeout 30s` を明示 — 2026-12-02
- [x] `dsh-selftest.timer`（週次 月 06:40）を作成・有効化 — 2026-12-02
- [x] Pocket ID を再作成し Memory=256MB / PidsLimit=256 を適用（`id=200`） — 2026-12-02
- [x] RTO/RPO と起動順・イメージ退避の注意を `backup-restore.md` に追記 — 2026-12-02
- [x] Caddy に `stop_grace_period: 20s` を設定（SIGKILL による強制終了を回避） — 2026-12-02
- [x] watchdog に「稼働中でも応答しないコンテナを個別に `docker restart`」する経路を追加 — 2026-12-02
- [x] 起動順の依存を実測・文書化（RTO/RPO と「cloudflared→入口 Caddy→Pocket ID」の順序、`pull_policy: never` の注意） — 2026-12-02
- [x] token 鮮度検査を値ベースに修正（10 秒毎の書き直しで mtime 判定が無効だった） — 2026-12-02
- [x] ingress 検査をホスト→サービスの対応比較に強化（`3 hosts mapped`） — 2026-12-02
- [x] `start-gate-stack.sh` の起動待機に :14181 と :18889 を追加 — 2026-12-02
- [x] selftest に Caddy validate・compose config・unittest を追加（`RESULT: PASS`） — 2026-12-02
- [x] `health-report` の Host 検査を 4 入口（18889/14443/14445/14446）へ拡張（すべて 400 を実測） — 2026-12-02
- [x] `verify-staging.sh` に退役スクリプトの存在検査を追加し、参照切れの doc link を修正 — 2026-12-02
- [x] `rd` のコメントを実態（クエリは載せない・認証後に `/` で再注入）に修正 — 2026-12-02
- [x] `/logout` の cross-site ガードを「トップレベル遷移は許可・サブリソースは拒否」に調整（img=403 / リンク=302 / 直接=302 を実測） — 2026-12-02
- [x] `ENCRYPTION_KEY` を持ち出せるよう `scripts/export-encryption-key.sh` を追加（パスフレーズ暗号化・値は非表示）。**別媒体への搬送と `age` の導入は利用者操作** — 2026-12-02
- [x] 本番 Caddyfile を `trial/caddy/Caddyfile.gate` へ改名し、compose・README・スクリプトの参照を更新 — 2026-12-02
- [x] Cookie 名を `__Host-dsh-passkey-agent` / `__Host-dsh-passkey-code` へ変更（`__Host-` 制約を満たすため Path=/ と Secure 前提）。既存セッションは再ログインが必要 — 2026-12-02
- [x] `Sec-Fetch-Site` 上書きは PWA 経路（`/` と `/gate-done`）に限定済みで、PWA cold launch の要件として維持（理由を本行に記録） — 2026-12-02
- [x] `/gate-done` 直接アクセス時にトークンを注入し、DSH のデバイスコード画面に入らないよう修正 — 2026-12-02
- [x] 通知の抑止・失敗理由を journal に残す（`suppressed by cooldown` / `send failed rc=`） — 2026-12-02
- [x] `health-report` に ingress 整合検査を追加（`site.env` と `/config` の host 一致、`OK (...)`） — 2026-12-02
- [x] register / login に `pids_limit` / `mem_limit` / `tmpfs` を追加し 4 本で揃えた — 2026-12-02
- [x] `DSH関連の failed user units` に対象外件数と名前を表示（`OK (0 (他 6 は対象外))`） — 2026-12-02
- [x] 付録 E を `app/id/code.$ZONE` に修正（ZONE=serpent.pp.ua） — 2026-12-02
- [x] Host 検査の既定値を `invalid.invalid`（フェイルクローズ）に変更 — 2026-12-02
- [x] 両 Caddyfile に `handle_errors` を追加し、502 を日本語の説明ページに — 2026-12-02
- [x] `watchdog` 自身の `Result`/`ExecMainStatus` も検査（`OK (ok)`） — 2026-12-02
- [x] `INT/TERM` で step とシグナルを記録し、stage を `.failed-*` へ退避 — 2026-12-02
- [x] `verify_staging.py` も `attic/retired-scripts/` へ退役（3 本すべて解消） — 2026-12-02
- [x] レポート §7 の 5 番を「Edge で代替済み（429 実測）」に、30 日→7 日に修正 — 2026-12-02
- [x] 同一内容の慢性 WARN は通知しない（`docs/.health-warn-signature` で比較） — 2026-12-02
- [x] スクリプト・テンプレートの `ts.net` 名を現行ホストへ置換（残存 0 件、`bash -n` OK） — 2026-12-02
- [x] IdP のクライアント名を `DSH` に変更（DB 更新） — 2026-12-02
- [x] `/logged-out`（未認証で見られる完了画面）を追加 — 2026-12-02
- [x] watchdog の復旧ループに 90 秒の実時間デッドラインを追加 — 2026-12-02
- [x] `dsh-token-export.service` に `OnFailure` を追加 — 2026-12-02
- [x] dsh-routes の死んだマウントを削除 — 2026-12-02
- [x] `X-Forwarded-For` を `{client_ip}` で上書き — 2026-12-02
- [x] `header` ブロックを Host 検査より前へ移動し 400 にも適用 — 2026-12-02
- [x] ログイン後の戻り先を `{path}` にしてディープリンクを保持（`/sessions/abc` を実測） — 2026-12-02
- [x] README の切替前節を履歴化、DECISIONS の D1/D4/D5/D6 を現行へ、FINAL-SUMMARY にバナー追加 — 2026-12-02
- [x] verify 判定も最終行基準に変更（FAIL は即 NG） — 2026-12-02
- [x] バックアップ判定を最新記録行（OK/FAIL/無記録）で行うよう修正 — 2026-12-02
- [x] `selftest` を独立 unit `dsh-selftest.service` に分割し、`Wants=` で連動 — 2026-12-02
- [x] `site.env.example` を追跡し、`cp`/`ln -s` の bootstrap を README に明記 — 2026-12-02
- [x] `--whitelist-domain` を `${PUBLIC_HOST:?}` に統一 — 2026-12-02
- [x] `health-report` に token freshness 検査を追加（agentrouter 起動時刻と比較、`OK (current)`） — 2026-12-02
- [x] `/` と `/gate-done` の 401 に日本語＋英語の案内を追加 — 2026-12-02
- [x] `/logout` に cross-site ガードを追加（`Sec-Fetch-Site: cross-site` は 403、通常は 302） — 2026-12-02
- [x] 監査ログの実 IP 化（`trusted_proxies` + `client_ip_headers CF-Connecting-IP`、`{client_ip}` 使用） — 2026-12-02
- [x] バックアップに cloudflared の config・unit 3 点・ingress.json・site.env を同梱 — 2026-12-02
- [x] `start-gate-stack.sh` から opencode の Basic 認証生成と 8446 Serve を削除 — 2026-12-02
- [x] 危険な `apply-web-gate.sh` / `start-web-gate.sh` / `cold-start-test.sh` を `attic/retired-scripts/` へ退役 — 2026-12-02
- [x] 復元手順を現行構成へ修正（system unit の再起動、cloudflared 復元、実測の期待値、鍵チェック） — 2026-12-02
- [x] opencode をパスキーゲートで公開（code → 14446 → 14183 → 49374）。ingress を http に修正し、302→IdP authorize→`opencode pair --url` でペアリング成立、`/api/info` への到達を確認 — 2026-12-02
- [x] hostname 集約を完了（400 文言を `{$PUBLIC_HOST}` 化、register の `APP_URL` を `${ID_HOST}` 化） — 2026-12-02
- [x] ホスト名を compose でも env 化（`trial/.env`→`site.env`、oauth2-proxy の URL を `${ID_HOST}`/`${PUBLIC_HOST}` に）。ログイン動線は維持 —
  2026-12-02
- [x] `:18889` に security header を追加（nosniff / Referrer-Policy / HSTS / -Via） — 2026-12-02
- [x] `DSH_AGENT_UPSTREAM` に既定値 `127.0.0.1:3081` を設定 — 2026-12-02
- [x] PWA バイパスを実ファイル列挙に変更（`/pwa/x.json` は 302 で認証要求を実測） — 2026-12-02
- [x] 退役設定の掃除（`dsh-routes.caddy` のマウント削除） — 2026-12-02
- [x] 旧前提 docs 4 本に deprecated バナーを追加 — 2026-12-02
- [x] レポートのドリフト修正（実施済み・1 本・cookie 7日・14181 検査） — 2026-12-02
- [x] 監視の穴を修正（security-scan 鮮度 40 日・advisory SKIP を WARN・token-export の stale で exit 1・backup の INT/TERM トラップ） —
  2026-12-02
- [x] 通知にクールダウンを追加（同一タイトル 30 分） — 2026-12-02
- [x] `/logout` を「ゲート Cookie 削除 → IdP end-session」の順に再設計。Pocket ID 側の Logout callback に `/oauth2/sign_out` を登録済み（DB
  で確認） —
  2026-12-02
- [x] cloudflared に `OnFailure` を追加し、watchdog に tunnel の 3 回リトライ検査を追加（トンネル断が 24h 見逃される穴を塞いだ） — 2026-12-02
- [x] backup の `if ! tar; then log "$?"` が常に 0 になるバグを修正し、失敗ステップ名を記録 — 2026-12-02
- [x] バックアップの復元 README を実態へ（env 非同梱・起動トークンは同梱） — 2026-12-02
- [x] Caddy の 4xx/5xx ログからクエリの `token` を削除（`format filter` + `query delete token`。ログに残らないことを実測） — 2026-12-02
- [x] 起動トークン入りの `inbox/dsh-launch-url-web.txt` を git 追跡から外し、`inbox/` を除外 — 2026-12-02
- [x] `sign_out` のサーバ側失効: `/logout` を追加し IdP の end-session へ 302。モバイル回線でログアウト→パスキー再ログインを実機確認（audit_logs に SIGN_IN 2 件） —
  2026-12-02
- [x] 静的起動トークン: DSH が起動毎に新トークンを生成するため実質ローテーション済み。loopback 直叩きは DSH 側の設計で封じ込め不可と整理 — 2026-12-02
- [x] 400 エラーを HTML（日英併記）で返すよう変更（`handle` + `header Content-Type` 構成。text/html を実測） — 2026-12-02
- [x] `~/.agents/bin/check.sh` に 3 ゲートを追加（hooks 実行権限・skill-lock の skillPath 存在・references 導線）。未整備の skillPath 12 件を検出 —
  2026-12-02
- [x] ホスト名を `site.env` に集約（Caddyfile は env 参照、compose は `env_file`）。到達と Host 400 を実測 — 2026-12-02
- [x] watchdog の heartbeat を health-report に追加（timer の `LastTriggerUSec` で 10 分以内を判定、`OK (0m)` を確認） — 2026-12-02
- [x] 49374 の固定化は不要化（opencode ゲート退役で Caddyfile の参照が 0 件） — 2026-12-02
- [x] passkey-gateway を git 管理下に（`.gitignore` に backup/attic/node-a を追加、秘密ファイル 0 件を確認して初回コミット） — 2026-12-02
- [x] エラーメッセージを日英併記に — 2026-12-02
- [x] `ENCRYPTION_KEY` は `register/pocket-id.env` を正とし、バックアップ内の写しは意図的な控え（0600）と整理 — 2026-12-02
- [x] マニフェスト 2 本は DSH 側の配信物で、ゲートでは変更不可と判断（アプリ側課題として分離） — 2026-12-02
- [x] `?token=` をログイン後の `rd` から除去（`{uri}` → `/`）。`?token=TEST` 付きリクエストでも `rd=https://app.serpent.pp.ua/` になることを実測 —
  2026-12-02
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
- [x] Cloudflare のレート制限を 1 ルールに集約（`/oauth2/` OR `/authorize`、IP 10 req/10s、Block 10s）。12 連打で 11 回目が 429 になることを実測 —
  2026-12-02
- [x] cloudflared トークンを再発行（再発行後も 4 接続を維持） — 2026-12-02
- [x] オフサイトバックアップを復旧（tar の権限エラーと `tailscale serve` の exit 1）。新世代 `auto-20261202-191111` は verify PASS、現行パスキー 2 本を同梱 —
  2026-12-02
- [x] Pocket ID を v2.19.3 へ更新（image digest 固定・DB integrity ok・パスキー 2 本維持・OIDC 遷移確認） — 2026-12-02
- [x] 旧ホスト残骸の一掃: 3 プロキシと 18888/18890/18891 を廃止し、`:18889` と `oauth2-proxy-agent` のみ残した（`ts.net` 参照 0 件） — 2026-12-02
- [x] `/trial` と 14443 の `/oauth2/*`（14180 行き）を撤去し、Pocket ID 専用オリジンに整理 — 2026-12-02
- [x] health-report の穴埋め: user unit の failed、DSH/14183 の検査、advisory の走査、鮮度 30h/54h、tunnel の現在接続数 — 2026-12-02
- [x] watchdog の監視対象を現行構成へ更新（退役ポート削除、診断行の誤誘導を解消） — 2026-12-02
- [x] cloudflared の metrics ポートを 20242 に固定 — 2026-12-02
- [x] 監視の通知経路を追加: `dsh-notify@.service` を 4 unit の `OnFailure=` に接続し、health-report は fail>0 か WARN 3 件以上で日次ダイジェストを送る —
  2026-12-02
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
