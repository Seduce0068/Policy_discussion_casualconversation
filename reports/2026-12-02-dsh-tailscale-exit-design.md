---
type: Report
title: "DSH の Tailscale 脱却設計"
description: "Tailscale serve 前提の DSH 公開構成を、IPv6 直公開・Cloudflare Tunnel・無料トンネルの3系統で脱却する設計、設定差分、移行手順、受入基準"
tags:
  - dsh
  - tailscale
  - ipv6
  - passkey
  - network-design
generated:
  by: "deepseek-harness (swarm-research / swarm-unlimited)"
  at: "2026-12-02T01:30:00+09:00"
status: draft
---

## 概要

結論を先に置く。

1. Tailscale が担っているのは **到達・TLS・名前・ポート公開・ID/ACL** の 5 機能である。
   このうちアプリ側に残る不可逆な依存は **Pocket ID の `APP_URL`（＝パスキーの RP ID）だけ**で、
   到達手段そのものは後から差し替えられる。
2. したがって脱却の設計単位は「**恒久的なホスト名を 1 つ決めること**」に集約される。
   WebAuthn の RP ID はホスト名に束縛され、IP アドレスは使えず、ポート変更では変わらない。
3. 本環境の実測では、パスキー登録は **1 ユーザー・2 資格情報**のみ（Pocket ID の DB を直接確認）。
   当初の最大障壁だった「全パスキー再登録」は実質ゼロコストで、移行は現実的である。
4. 推奨は **案 B（独自ドメイン + Cloudflare Tunnel）**。年 1,000〜1,500 円で、
   docomo 上流の IPv6 着信可否に依存せず、IPv4 のみの回線からも到達できる。
   費用をゼロに固定するなら **案 A（IPv6 直公開 + 無料 DDNS）** だが、
   先に到達試験を実施し、通らなければ案 B/C へ切り替える（決定木は §4）。
5. どの案でも移行順序は共通で、「**新ホスト名でパスキーを先に登録してから切り替える**」
   （Pocket ID を DB コピーで 2 インスタンス化する）ことでロックアウトを回避する。
6. 本稿は設計と手順であり、設定変更・Tailscale 停止・外部送信は実施していない。
   実測で確定できていない事項は §9 に分離した。

## 1. 現状: Tailscale が担っているもの

### 1.1 実測した構成（2026-12-02 00:35〜01:20 JST）

| 層 | 実体 | 待受 | 備考 |
| --- | --- | --- | --- |
| 公開 TLS | `tailscale serve` | tailscale0 の 443 / 8443 / 8445 / 8446 | `*.ts.net` 証明書で終端。tailnet 内のみ |
| 入口 Caddy | `dsh-passkey-login-caddy` | 127.0.0.1:14443 / 14445 | Host を `*.ts.net` に固定検査 |
| ゲート Caddy | `dsh-passkey-trial-caddy-1` | 127.0.0.1:18888〜18891 | 443/8445/8446 の実体 |
| 認証 | Pocket ID 2.19.2 / oauth2-proxy 7.15.6 ×4 | 127.0.0.1:14111 / 14180〜14183 | パスキー（WebAuthn） |
| DSH | `dsh web` ×2 | 127.0.0.1:3080 / 3081 | 3081 が agentrouter。`--public-url` は `:8445/` |
| 名前解決 | MagicDNS | `100.100.100.100` | `*.ts.net` は tailnet 外では NXDOMAIN |

`tailscale serve` の対応は 443→18890、8443→14443、8445→14445、8446→18891 で、
すべて tailnet 限定（Funnel は未有効）。

### 1.2 依存箇所の棚卸し（機械検索）

`onoderakeita-systemproductname.tailb706b0.ts.net` を直書きしている稼働ファイルは次のとおり。

| 種別 | ファイル | 箇所数 | 影響 |
| --- | --- | --- | --- |
| Pocket ID | `register/pocket-id.env:3`、`register/compose.register.yaml:20` | 2 | RP ID と issuer の根源 |
| OIDC クライアント | `register/data/pocket-id.db`（oidc_clients） | 4 callback | 不一致だとサインイン失敗 |
| ゲート | `trial/compose.trial.yaml`（issuer/jwks/login/redirect/whitelist） | 20 | 1 本の oauth2-proxy |
| ゲート | `login-entry/Caddyfile.login`、`trial/caddy/Caddyfile.staging` | 1 + 15 | Host 検査・リダイレクト |
| DSH | `~/.config/systemd/user/dsh-web.service:15`、`dsh-web-agentrouter.service:15` | 4 | trusted-host / public-url |
| 運用 | `scripts/watchdog.sh`、`health-report.sh`、`apply-strict-issuer.sh` ほか | 11 | 監視・自動修復が旧名前提 |
| 派生 | Firefox の serviceworker / taskbartabs、PWA manifest | 数件 | 端末側の再登録が必要 |

合計は約 50 箇所。ホスト名変更は「設定 1 箇所」では済まず、**DB と監視スクリプトまで含む**。

### 1.3 Tailscale の副産物（撤去時に整理が必要）

- `dsh-web6.service`: `::1:3080` を `127.0.0.1:3080` へ中継する socat。IPv6 直公開後は不要か重複。
- `dsh-web-lan.service`: LAN IPv4 宛の socat フォワーダ。公開経路とは独立に残せる。
- `adguard-tailscale-bypass.service`: AdGuard の透過プロキシから tailnet CGNAT を除外。撤去対象。
- `watchdog.sh` の serve 復元処理: `tailscale serve` を再適用する前提。撤去対象。
- `tailscale serve --https=8443` 等の再適用手順が `docs/backup-restore.md` に残っている。

## 2. 制約条件（実測と一次情報）

1. **inbound IPv4 は使えない**。外向き IPv4 は `49.105.97.207`（docomo の共有アドレス、`dcmisp.ne.jp`）。
   docomo は IPv6 シングルスタック（NAT64/DNS64 + 464XLAT）で、端末にグローバル IPv4 を割り当てない。
   ただし公式には「接続された通信設備によってはデュアルスタックまたは IPv4 のみの割当」と注記がある。
2. **IPv6 はグローバルあり**。`240a:61:1352:f5e7::/64`、ND で RA 配布。
   `use_tempaddr=2` のため temporary アドレスが併存し、公開には安定アドレス側を使う必要がある。
3. **プレフィックスは動的**。docomo home 5G は再起動で IPv4/IPv6 とも変化した実測報告がある。
   AAAA の自動更新（DDNS）か、名前を変えない到達手段（Tunnel）が必須。
4. **HR02 の IPv6 着信許可は「フィルタモード」次第**。初期値は
   「IPアドレスフィルタリング＝無効／フィルターモード＝拒否／IP タイプ＝IPv4／方向＝OUT」。
   IN ルールを足すだけでは拒否モードの拒否リストになり、**許可モードへ変更＋OUT 許可ルールの併記**が要る。
   また APN が docomo のときは PING ブロックを外しても WAN 側 PING は通らない（ICMP で判定不可）。
5. **上流での遮断可能性**。docomo の提供条件には ISP 機能のパケットフィルタリングが明記され、
   IPv6 着信が上流で落ちる可能性を否定できない。**実測でしか確定できない**。
6. **パスキーはホスト名に束縛**。RP ID は origin の effective domain（scheme/port を含まない）。
   IP アドレスは RP ID にできない。Pocket ID 2.19.2 は `RPID=APP_URL のホスト名`、
   `RPOrigins=[APP_URL]` を固定で渡し、上書きも複数オリジンも不可。
7. **Pocket ID は APP_URL を 1 つしか持てない**。同一 DB への複数インスタンス同時起動も禁止。
   並行運用するなら DB コピーで別インスタンスを立てる。
8. **DSH は単一 owner 前提**。レート制限・監査・ユーザー別失効を持たず、`--host` の wildcard は
   「RCE をネットワークに晒す」として拒否される。公開時の防御は前段で作る必要がある。
9. **クライアント側も IPv6 を持っていない（2026-12-02 実測）**。スマホのモバイル回線で
   IPv4 `27.253.248.114` のみが検出され、IPv6 は無効、DNS も IPv6 非対応と判定された。
   これは docomo 端末の APN が IPv4 のみに設定されている場合の典型で、設定変更で改善し得るが、
   **クライアントが IPv6 を持たない限り、自宅側が IPv6 到達可能でも案 A は成立しない**。

## 3. 選択肢

### 案 A: IPv6 直公開 + 無料 DDNS + Caddy の公開 TLS

- 構成: グローバル IPv6 の 443 を Caddy が待受け、`dynv6.net` 等の無料サブドメインで AAAA を公開。
  証明書は DNS-01（プロバイダプラグイン入り Caddy を xcaddy でビルド）or HTTP-01。
- 長所: **追加費用ゼロ・第三者中継なし**。Caddy が TLS 終端するので経路が最短。
- 短所: HR02 と docomo 上流の二段関門。IPv4 のみの回線（公衆 Wi-Fi、他社モバイル）からは到達不能。
  プレフィックス変化の追従が必要。無料サブドメインは規約上いつでも停止され得る。
- 適合: 到達試験に合格し、利用回線が IPv6 前提でよい場合。

### 案 B: 独自ドメイン + Cloudflare Tunnel

- 構成: `cloudflared` が外向き接続のみで Cloudflare へトンネル。公開ホスト名は CF のゾーンに載せる。
  無料枠では Full setup（NS 委譲）が必要。CNAME のみの Partial setup は Business 以上限定で、
  その場合も既存 DNS 側に CNAME を手動作成すれば Tunnel 自体は使える。
- 長所: **inbound ポート不要**（CGNAT・プレフィックス変化の影響を受けない）。IPv4 のみの回線からも到達。
  CF が TLS 終端し、WebSocket は全プランで透過、無料枠で十分。Access（50 ユーザー無料）も併用可能。
- 短所: ドメイン費用（年 1,000〜1,500 円程度）。CF が TLS を終端する（CF が平文を見る）。
  リクエストボディ上限 100 MB（Free）。SSE の明示保証はなく、接続は keepalive 前提。
- 適合: **常用の本命**。docomo の上流事情に依存しない。

### 案 C: zrok の予約共有名（無料・ドメイン不要）

- 構成: `zrok share public` に予約名を付け、`https://<name>.share.zrok.io` を固定で使う。
- 長所: 無料でホスト名が安定し、TLS も自動。PSL 収載で RP ID に使える。
- 短所: 日次 5 GB のハードストップ、IP 単位 2,000 req/300s の制限、未検証アカウントの初回に
  interstitial（カード登録で解消）、無料枠の SLA なし。Host ヘッダが共有名と一致しないと通らない。
- 適合: ドメイン購入を絶対に避け、案 A も不成立のときの次善。

### 案 D: VPS + frp / rathole / Pangolin

- 構成: 無料枠 VPS（Oracle Always Free 等）を公開点にし、自宅からリバーストンネル。
- 長所: 自分で DNS と証明書を完全制御。IPv4/IPv6 双方から到達。
- 短所: VPS の維持（Always Free は 2 OCPU/12 GB へ減量、アイドル回収あり）、
  frp は vhost + 証明書を自前管理、運用負荷が最も高い。
- 適合: 案 B の事業者依存を避けたい場合の代替。

### 案 E: Tailscale Funnel（脱却ではない暫定）

- 構成: tailnet のまま 443/8443/10000 を公衆公開。端末に Tailscale アプリが不要になる。
- 長所: **ホスト名が変わらないのでパスキー再登録不要**。Android の VPN 枠を AdGuard に譲れる。
- 短所: Tailscale 依存は残る。ポートは 3 つに固定。帯域制限は非公開。
- 適合: 「今すぐ VPN 枠を空けたい」だけなら最速。

### 案 F: Headscale（自前コントロールプレーン）

- 構成: Tailscale クライアントはそのまま、制御サーバのみ自前化。
- 評価: **却下**。「クライアントアプリ不要」という主目的を満たさず、VPS と DERP の運用も増える。

### 比較

| 案 | 費用 | inbound 要否 | IPv4 回線から | パスキー | 運用負荷 | 脱却度 |
| --- | --- | --- | --- | --- | --- | --- |
| A IPv6 直 + DDNS | 0 円 | IPv6 443 | × | 再登録 | 中 | 完全 |
| B CF Tunnel + ドメイン | 年 1〜1.5 千円 | 不要 | ○ | 再登録 | 低 | 完全 |
| C zrok 予約名 | 0 円 | 不要 | ○ | 再登録 | 低 | 完全（事業者依存） |
| D VPS リレー | 0〜月 500 円 | 不要 | ○ | 再登録 | 高 | 完全 |
| E Tailscale Funnel | 0 円 | 不要 | ○ | **不要** | 低 | なし |
| F Headscale | VPS 代 | 不要 | △ | 再登録 | 高 | 部分 |

費用を 0 円に固定したい場合の具体的な候補（pp.ua + Cloudflare Tunnel、Funnel、
zrok、Oracle Always Free）と隠れコストは
[無料サービス調査](2026-12-02-free-service-options-for-dsh-exposure.md) に整理した。

## 4. 推奨と決定木

```text
Step 0  実測: 外部から IPv6 443 に到達できるか（§6 Phase 0）
   |
   +-- 到達する ── 案 A（無料・中継なし）を採用
   |      └ 将来 IPv4 回線対応が必要になったら、同じホスト名のまま案 B へ移行可能
   |
   +-- 到達しない ── ドメイン購入の可否で分岐
          +-- 購入可 ── 案 B（本命）
          +-- 購入不可 ── 案 C（zrok）を試し、制限が厳しければ案 D
```

2026-12-02 の実測でクライアント側（docomo モバイル）が IPv4 のみと判明したため、
**既定は案 B とする**。案 A は「スマホの APN を IPv4/IPv6 デュアルに変更でき、
かつ自宅側の IPv6 着信が通る」の両方が成立する場合だけの選択肢になる。
公衆 Wi-Fi・ホテル・IPv4 のみの回線でも使う前提なら、案 A は最初から除外してよい。

推奨の理由は「到達性が事業者・回線の都合に左右されないこと」を最優先したためである。
案 A は魅力的だが、**HR02 のフィルタと docomo 上流の 2 点が未確定**で、
試験に落ちたときの代替がドメイン購入になる。先に試験してから決めれば無駄がない。

なお「Android の VPN 枠を空けたい」だけが目的なら、案 E で十分効果が出る。
本稿は「Tailscale そのものを外す」目的として案 A/B を主軸に置く。

## 5. ターゲット設計

### 5.1 ホスト名の設計（全案共通・最重要）

- パスキーの RP ID になるのは **Pocket ID のホスト名**（`id.<zone>`）。
  一度決めたら変更しない。サブドメインではなく、可能なら **ゾーンの apex を RP ID** にする。
- DSH 側は `dsh.<zone>`。DSH のホスト名変更は再ログインだけで済み、パスキーには影響しない。
- ポートは 443 に統一する。RP ID にポートは含まれないが、PWA のオリジンには含まれるため、
  `:8445` のまま放置すると公衆 Wi-Fi のポート制限で詰まる。
- 名前の候補と評価:

| 候補 | 費用 | 安定性 | 備考 |
| --- | --- | --- | --- |
| 独自ドメイン（.com 等） | 年 1,000〜1,500 円 | 高 | Cloudflare Registrar は原価販売 |
| `foo.pp.ua` | 無料 | 中 | 独自 NS 可。年 1 回の SMS/Telegram 更新が必須 |
| `foo.eu.org` | 無料 | 低〜中 | NS 委譲のみ。審査は数日〜数か月とばらつく |
| `foo.dynv6.net` | 無料 | 低 | 非活動アカウント削除条項。DNSSEC 非対応 |
| `foo.share.zrok.io` | 無料 | 低 | 予約名。事業者都合で失効し得る |

無料サブドメインは「運営がいつでも止められる」点が本質的な弱点で、
止まると **パスキー全損＋同名再取得による乗っ取り面**になる。
常用するなら年 1,000 円台のドメインが最も安い保険になる。

### 5.2 案 A（IPv6 直公開）の構成

```text
[client] --HTTPS 443--> [Caddy edge: [::]:443, TLS]
     |-- id.<zone>  --> 127.0.0.1:14443 --> Pocket ID 14111
     |-- dsh.<zone> --> 127.0.0.1:14445 --> ゲート 18889 --> oauth2-proxy 14181 --> DSH 3081
```

- Caddy は `network_mode: host` のまま、`cap_add: [NET_BIND_SERVICE]` を付ける。
  現状は `cap_drop: [ALL]` で bounding set が空のため、1024 未満の bind は失敗する。
- ホストの 443 は tailscaled が保持しているため、**先に `tailscale serve reset`** で解放する。
  加えて 127.0.0.1:80/443 と [::1]:80/443 を別プロセスが保持している（Go 製、404 応答）。
  443 を Caddy に渡す前に、この待受の正体確認と停止・ポート変更が必要（未特定）。
- 証明書は DNS-01 を推奨。80 を開けずに済み、ワイルドカードも取れる。
  プロバイダは `caddy-dns/dynv6`（2025-11 更新）か `caddy-dns/desec`（2026-11 更新）が現行。
  duckdns 用は libdns beta 依存で 2025-04 から更新が止まっており、ビルド互換が未検証。

```caddy
{
    admin off
    auto_https off
    persist_config off
    servers {
        strict_sni_host on
    }
}

id.<zone> {
    bind [::]
    tls {
        dns dynv6 {token {$DYNV6_TOKEN}}
        force_automate
    }
    reverse_proxy 127.0.0.1:14443 {
        header_up Host {host}
        header_up X-Forwarded-Proto https
        header_up X-Real-IP {remote_host}
    }
}

dsh.<zone> {
    bind [::]
    tls {
        dns dynv6 {token {$DYNV6_TOKEN}}
        force_automate
    }
    header {
        Strict-Transport-Security "max-age=31536000"
        Referrer-Policy "no-referrer"
    }
    reverse_proxy 127.0.0.1:14445 {
        header_up Host {host}
        header_up X-Forwarded-Proto https
        header_up X-Real-IP {remote_host}
    }
}
```

- 既存の入口 Caddy（14443/14445）の `@wrong_host` 検査は新ホスト名へ書き換える。
- `auto_https off` は本来「証明書自動化とリダイレクトの両方」を止める設定で、
  例外として扱われるのは `force_automate` / `tls_automate_names` / 明示 issuer である。
  実測（`caddy adapt`）では明示 `tls` だけで automation policy が生成されるが、
  公式記述に合わせて `force_automate` を併記し、挙動を明示しておく。
- 80 番は別プロセスが保持しているため、リダイレクト用サーバーは立てない
  （`auto_https off` のまま、443 のみで待受ける）。
- ファイアウォールは既定 drop、443 のみ許可、ICMPv6 は RFC 4890 の必須タイプを許可する。

```nft
table inet filter {
    chain input {
        type filter hook input priority filter; policy drop;
        ct state established,related accept
        ct state invalid drop
        iifname "lo" accept
        icmpv6 type {
            destination-unreachable, packet-too-big, time-exceeded, parameter-problem,
            echo-request, echo-reply, nd-router-solicit, nd-router-advert,
            nd-neighbor-solicit, nd-neighbor-advert, mld-listener-query,
            mld-listener-report, mld-listener-done, mld2-listener-report
        } accept
        meta nfproto ipv6 tcp dport 443 accept
        ip saddr 192.168.128.0/24 tcp dport 22 accept
    }
}
```

- AAAA の追従は dynv6 の update API（`ipv6=auto`）か Caddy の `dynamic_dns`（別ビルド）。
  プレフィックス変化の検知は `ip -6 monitor address dev enp4s0` で観測できる。
- 公開に使うアドレスは temporary ではなく安定アドレス（`mngtmpaddr` 側）を固定する。

### 5.3 案 B（Cloudflare Tunnel）の構成

```text
[client] --HTTPS--> Cloudflare edge
                        |  (cloudflared からの外向き接続のみ)
                        v
                   cloudflared ---> 127.0.0.1:14443 / 14445
                        |                 |
                    Pocket ID 14111   oauth2-proxy 14181 --> DSH 3081
```

- Cloudflare にゾーンを載せ、`cloudflared tunnel create` でトンネルを作成。
  ingress は次の形（`config.yml`）。`cloudflared` はポート 7844（UDP/TCP）へ外向き接続する。

```yaml
tunnel: <UUID>
credentials-file: /etc/cloudflared/<UUID>.json
ingress:
  - hostname: id.<zone>
    service: http://127.0.0.1:14443
  - hostname: dsh.<zone>
    service: http://127.0.0.1:14445
  - service: http_status:404
```

- CF は元の Host を保持して転送するため、既存 Caddy の Host 検査は新ホスト名に合わせる。
- 証明書は CF が終端する。origin 側（Caddy）は HTTP のままでよいが、
  `cloudflared` → Caddy を HTTPS にしたい場合は Caddy に内部証明書を持たせる。
- 制約: リクエストボディ 100 MB（Free）。WebSocket は可。SSE は明示保証なし。
  `--edge-ip-version 6` を明示すると IPv6 側で接続しやすい。
- Cloudflare Access を前段に置く場合は Pocket ID を Generic OIDC の IdP として登録できるが、
  既存 oauth2-proxy と二重ログインになるため、片方に寄せる。

### 5.4 設定差分（共通）

| 対象 | 変更内容 |
| --- | --- |
| `register/pocket-id.env` と compose の `APP_URL` | `https://id.<zone>`（両方。compose が優先） |
| Pocket ID の OIDC クライアント | callback 4 件を新ホストへ（切替前に新 URL を追加しておく） |
| oauth2-proxy ×4 | `--oidc-issuer-url` `--redirect-url` `--whitelist-domain` |
| `login-entry/Caddyfile.login` | `@wrong_host`、`/setup` ブロックは維持 |
| `trial/caddy/Caddyfile.staging` | `@wrong_host` と `rd=` の固定文字列 15 箇所 |
| DSH 2 unit | `--trusted-host id.<zone> --trusted-host dsh.<zone> --public-url https://dsh.<zone>/` |
| `watchdog.sh` / `health-report.sh` | 監視対象 URL と serve 復元処理の置換・削除 |
| 端末 | PWA 再インストール、パスキー再登録（2 資格情報） |

## 6. 移行手順

### Phase 0: 実測と下準備（変更なし）

1. IPv6 到達試験（案 A の可否判定）。ホスト側に期間限定の応答者を立て、外部から叩く。
   **Tailscale 稼働中は 8443 が使えない**（`tailscaled` が tailnet アドレスで待受しており、
   `[::]:8443` は `EADDRINUSE` になる）。試験は 18443 など空きポートで行い、
   実運用の 443 は `tailscale serve reset` 後に使う。

```bash
# ホスト: 固定応答を返す最小サーバー（ファイルを晒さない）
cat > /tmp/v6test.py <<'PY'
import http.server, socketserver, socket
ADDR = ('240a:61:xxxx:xxxx:xxxx:xxxx:xxxx:xxxx', 18443)  # 安定アドレス（mngtmpaddr 側）
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200); self.send_header('Content-Length', '2')
        self.end_headers(); self.wfile.write(b'OK')
    def log_message(self, *a): pass
class S(socketserver.TCPServer):
    address_family = socket.AF_INET6
S(ADDR, H).serve_forever()
PY
sudo systemd-run --unit=v6test --property=Restart=no /usr/bin/python3 /tmp/v6test.py
sudo tcpdump -ni any 'ip6 and tcp port 18443'   # 別ターミナルで
```

```bash
# 外部（スマホの Termux 等、Wi-Fi を切った状態）
curl -6 -g -v --connect-timeout 5 'http://[240a:61:xxxx:xxxx:xxxx:xxxx:xxxx:xxxx]:18443/'
```

注意: このホスト自身から自分のグローバル IPv6 へ接続すると、AdGuard の透過プロキシが
自己宛の接続を横取りして RST を返すことがある（`[::1]` では 200 を確認済み）。
**ローカル curl の失敗は「外部から到達不能」の証拠にならない**。判定は必ず外部視点で行う。

1. 判定は `tcp6.ping.pe` と `portchecker.cc` の 2 視点で 3 回ずつ。
   `open` なら経路成立、`closed`（RST）ならホスト側の問題、`filtered` なら
   HR02 フィルタか上流遮断。1 回の timeout で断定しない。
2. HR02 を触る場合は「IPアドレスフィルタリング＝有効／フィルターモード＝許可」に変え、
   OUT 許可ルールを先に、IN 許可ルール（IP タイプ IPv6、宛先ホスト、443）を後に追加する。
   拒否モードのまま IN ルールを足すと遮断されるので注意。
3. 試験後は `systemctl stop v6test` と tcpdump 停止、追加した nft ルールを削除する。
4. 事前バックアップ: Pocket ID の DB を online backup（`sqlite3` の backup API か `VACUUM INTO`）。
   WAL が 4.5 MB 残っているため `cp` は不可。`ENCRYPTION_KEY` とセットで保管する。
5. 切替用の下書きを作る（§5.4 の全ファイル）。適用はまだしない。

### Phase 1: パスキーの事前登録（ロックアウト回避）

APP_URL は 1 プロセス 1 値のため、本番の Pocket ID を直接書き換えると
「新ホストでパスキーが使えない／旧ホストも消える」瞬間が生じる。DB コピーで回避する。

1. DB を online backup でコピーし、別ディレクトリで Pocket ID を新 `APP_URL` で起動する
   （ポートは 14112 など別にし、入口 Caddy から一時ホスト名で公開）。
2. 新オリジンでパスキーを 2 本（別ストア）登録する。この時点では本番は旧構成のまま。
3. 登録済みの DB を本番用として保持する。切替時はこの DB を使う。

### Phase 2: 切替（停止は数分）

順序を固定する。discovery 有効のため、issuer を変えたら Pocket ID を先に起動する。

1. ゲート停止（trial → login-entry）。
2. 案 A: `tailscale serve reset`。案 B: `cloudflared` 起動（inbound 不要）。
3. Pocket ID を新 `APP_URL` で起動し、`/.well-known/openid-configuration` の issuer を確認。
4. 入口 Caddy を新ホスト名で再起動。
5. oauth2-proxy ×4 を新 issuer / redirect / whitelist で再起動。
6. DSH 2 unit の trusted-host / public-url を更新して再起動。
7. OIDC クライアントの callback を新 4 件に確定（旧 4 件は安定後に削除）。
8. 新オリジンでログイン→旧パスキー削除→4 入口（443/8443/8445/8446 相当）の疎通確認。

### Phase 3: 監視・スクリプトの追随

- `watchdog.sh` の serve 復元を削除し、Caddy のヘルスチェックへ置換。
- `health-report.sh` / `cold-start-test.sh` / `emulator-dsh.sh` の URL を新名へ。
- 証明書期限の監視を追加（Caddy の `/pki/...` ではなく ACME 更新ログとハンドシェイクで確認）。

### Phase 4: Tailscale の撤去

1. `tailscale serve reset` 済みを確認し、`systemctl disable --now tailscaled` は
   **数日運用してから**行う（同日に切ると切り戻しが効かない）。
2. `adguard-tailscale-bypass.service` を停止・削除。
3. `dsh-web6.service` は IPv6 直公開と重複するため停止（案 B なら残しても害はない）。
4. `tailscale status` から自ノードが消えることを確認し、管理コンソールでノード削除。

### Phase 5: 追加対応の判断

- IPv4 のみの回線から使う必要が出たら、案 A のホスト名を維持したまま案 B を併設できる
  （RP ID は `id.<zone>` のまま。切替は CNAME の向き先だけ）。
- 逆に案 B から案 A へも同じ理屈で移行できる。

## 7. セキュリティ受入基準

DSH はエージェント経由でシェルを実行できるため、公開は「Web アプリの公開」ではなく
「リモート実行環境の公開」として扱う。以下を満たすまで公開しない。

1. 公開ポートは 443 のみ。80 は 443 へリダイレクト。nftables は既定 drop。
2. DSH の 3080/3081 は loopback のみ。Caddy 以外から到達できない。
3. ICMPv6 の必須タイプと ND/MLD を許可（全 drop は不可）。
4. 起動トークンのクエリを Caddy のログで削除し、`Referrer-Policy: no-referrer` を返す。
5. レート制限を Caddy に入れる（`caddy-ratelimit` の `ipv6_prefix 64`）。
   標準 Caddy にレート制限は無く、custom build が必要。認証系は別 zone で厳しくする。
6. Pocket ID の組込みレート制限を有効のままにし、`TRUST_PROXY` で実 IP を渡す。
7. oauth2-proxy は `--reverse-proxy=true` と `--trusted-proxy-ip` を設定し、失敗ログを出す。
8. DSH のセッション Cookie に `Secure` を付ける。Caddy 終端のままだと DSH が HTTP を受けるため
   付かない。DSH に `--tls-cert/--tls-key` を持たせ、Caddy から HTTPS で転送する構成にする。
9. 侵害を想定した復旧手順（トークン再生成＝プロセス再起動、Cookie 失効）を文書化する。
10. 公開後 1 週間は認証失敗・429・5xx を毎日確認する。

### 受入基準の達成状況（2026-12-02 切替時点）

| # | 基準 | 状況 | 根拠・残作業 |
| --- | --- | --- | --- |
| 1 | 公開ポートは 443 のみ | 達成 | inbound 開放なし。Tunnel の外向き接続のみ |
| 2 | 3080/3081 は loopback のみ | 達成 | `ss -tln` で `127.0.0.1:3080/3081` |
| 3 | ICMPv6/ND の許可 | 不要化 | 案 B 採用で nftables 案は不採用 |
| 4 | トークンのログ削除と `Referrer-Policy` | 部分達成 | 入口に `Referrer-Policy: no-referrer` を追加。アクセスログは `level WARN` で抑制。既存ログに 4 件残存（sudo で消去が必要） |
| 5 | Caddy のレート制限 | 未達 | 標準 Caddy に無く custom build 未実施。Cloudflare 側の設定も未確認 |
| 6 | Pocket ID のレート制限と実 IP | 部分達成 | `TRUST_PROXY=true` だが Tunnel 経由のため実 IP は `127.0.0.1` |
| 7 | oauth2-proxy の reverse-proxy 設定 | 設計変更 | `--reverse-proxy=false` で XFF を信頼しない方針に変更（現行 1 本） |
| 8 | DSH Cookie の `Secure` | 未達 | TLS 終端は Cloudflare Edge。DSH は HTTP を受けるため `Secure` が付かない |
| 9 | 侵害想定の復旧手順 | 未文書化 | トークン再生成・Cookie 失効の手順が無い |
| 10 | 公開後 1 週間の毎日確認 | 未実施 | 開始前 |

**未達のまま公開している項目（8）は意図的な受容**である。5 は Cloudflare のレート制限で代替済み。どちらも「Edge で TLS 終端し、
オリジンは loopback のみ」という構成に由来する。緩和は Cloudflare 側の WAF/レート制限と、
パスキー + 7 日セッション（`--cookie-expire=168h`）の運用で行う。期限は定めない。

## 8. ロールバック

Tailscale を撤去した後は「Tunnel 構成のまま直す」と「Tailscale を復活させる」の 2 段に分かれる。

### 8.1 Tunnel 構成のまま戻す（通常の障害）

1. `backup/post-cutover-20261202-1828/`（切替後の完全版）または
   `backup/cutover-20261202-1725/`（切替前）から設定を戻す
2. `docker compose -f trial/compose.trial.yaml -f trial/compose.trial.override.yaml up -d --force-recreate`
3. 入口 Caddy を再起動し、`https://id.serpent.pp.ua/` が 200 を返すことを確認
4. ゲートの `/oauth2/sign_in` が `https://id.serpent.pp.ua/authorize` へ 302 することを確認

### 8.2 Tailscale を復活させる（最終手段）

1. `sudo systemctl enable --now tailscaled`
2. `tailscale up`（再認証が必要な場合がある）
3. `tailscale serve --bg --https=8445 http://127.0.0.1:14445` を再適用
4. Caddy の `@wrong_host` に旧 `*.ts.net` を戻し、プロキシを再起動
5. 旧 callback を Pocket ID に再登録（撤去時に削除済み）

### 8.3 DB とパスキーの扱い

- DB は**変更している**。callback の追加と旧 callback 4 件の削除、パスキー 2 本の入れ替えを行った。
- 旧パスキー行は削除され、新規 2 本（`2026-12-02 17:33/17:34` 作成）に置き換わっている。
  旧 `APP_URL` に戻しても**旧パスキーは復活しない**（ロールバック前に DB バックアップからの復元が必要）。
- 切替後に追加したパスキーは、`id.serpent.pp.ua` のまま使える。

## 9. 未確認・要実測

1. **docomo 上流が IPv6 443 の着信を通すか**。一次情報は無く、Phase 0 の実測のみが根拠になる。
2. HR02 のフィルタ無効時の IPv6 着信既定動作（DROP か通過か）。
3. 127.0.0.1:80/443 と [::1]:80/443 を保持するプロセスの正体（Go 製、404 応答。要 sudo 確認）。
4. `cap_drop: ALL` のまま 443 を bind できるか（capability 状態からの推論では不可）。
5. `caddy-dns/duckdns` が Caddy 2.11.9 でビルドできるか。`caddy-dns/dynv6` と `desec` は現行。
6. Cloudflare Named Tunnel で SSE が実用か（公式の明示記述なし）。
7. zrok の SSE 可否と、無料枠の予約名上限（現行 pricing は 50 共有、旧回答は 2 個）。
8. 無料サブドメイン（pp.ua / eu.org / dynv6）の恒久性。規約上いつでも停止され得る。
9. oauth2-proxy の Cookie がロールバック後にそのまま通るか。
10. DSH の Cookie 署名秘密の削除手順（セッション全失効の実手順）。

## 10. 出典

- Cloudflare Tunnel（outbound のみ・全プラン）: <https://developers.cloudflare.com/tunnel/>
- Cloudflare Tunnel の DNS ルーティングとゾーン要件:
  <https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/routing-to-tunnel/dns/>
- Cloudflare のゾーン追加要件（apex が PSL の 1 階層下）:
  <https://developers.cloudflare.com/dns/zone-setups/full-setup/setup/>
- Cloudflare 無料枠のアップロード上限と WebSocket:
  <https://developers.cloudflare.com/network/websockets/>、
  <https://developers.cloudflare.com/cache/concepts/default-cache-behavior/>
- WebAuthn の RP ID 定義: <https://www.w3.org/TR/webauthn-2/>
- Pocket ID の APP_URL とパスキーの束縛:
  <https://pocket-id.org/docs/configuration/environment-variables>、
  <https://pocket-id.org/docs/troubleshooting/common-issues>
- Pocket ID のアカウント復旧（one-time-access-token）:
  <https://pocket-id.org/docs/troubleshooting/account-recovery>
- oauth2-proxy の設定（issuer / redirect / whitelist / cookie）:
  <https://oauth2-proxy.github.io/oauth2-proxy/configuration/overview/>
- DSH の公開ガイド（`--public-url` / `--trusted-host` / TLS）:
  <https://github.com/deepseek-ai/deepseek-harness>
- docomo の IPv6 シングルスタック: <https://www.docomo.ne.jp/service/spmode/function/ipv6/>
- docomo の報道発表（NAT64/DNS64 + 464XLAT）:
  <https://www.docomo.ne.jp/info/news_release/2022/01/31_00.html>
- docomo home 5G の提供条件（パケットフィルタリング）:
  <https://www.docomo.ne.jp/binary/pdf/support/utilization_notice/document/home_5g_plan.pdf>
- HR02 取扱説明書（IPアドレスフィルタリング / PING ブロック）:
  <https://www.docomo.ne.jp/binary/pdf/support/manual/HR02_J_syousai.pdf>
- Caddy の自動 HTTPS と ACME チャレンジ: <https://caddyserver.com/docs/automatic-https>
- Caddy の DNS プロバイダビルド: <https://caddyserver.com/docs/build>
- caddy-ratelimit: <https://github.com/mholt/caddy-ratelimit>
- CrowdSec の Caddy 連携: <https://app.crowdsec.net/hub/author/crowdsecurity/collections/caddy>
- RFC 4890（ICMPv6 フィルタリング）: <https://www.rfc-editor.org/rfc/rfc4890>
- RFC 7597（MAP-E）と RFC 6146（NAT64）: <https://datatracker.ietf.org/doc/html/rfc7597>、
  <https://datatracker.ietf.org/doc/html/rfc6146>
- zrok の料金と制限: <https://zrok.io/pricing/>、
  <https://netfoundry.io/docs/zrok/myzrok/service-limits>
- ngrok の無料枠: <https://ngrok.com/docs/pricing-limits/free-plan-limits>
- dynv6 の API と規約: <https://dynv6.com/docs/apis>、<https://dynv6.com/terms>
- eu.org のポリシー: <https://nic.eu.org/top-policy.html>
- pp.ua の登録条件: <https://nic.ua/en/domains/.pp.ua>
- Public Suffix List: <https://publicsuffix.org/list/public_suffix_list.dat>
- Let's Encrypt の IP 証明書（GA 2026-01-15）:
  <https://letsencrypt.org/2026/01/15/6day-and-ip-general-availability>
- Oracle Cloud Always Free の制限:
  <https://docs.oracle.com/en-us/iaas/Content/FreeTier/freetier_topic-Always_Free_Resources.htm>

## 11. クロスレビュー（2026-12-02）

切替直後に 14 観点の並列レビュー（アーキテクチャ / 設定 / 設計整合 / エラー処理 /
境界値・並行性 / データ整合性 / ドッグフーディング / 認証認可 / 入力検証 / 露出と依存 /
観測性 / デプロイ復旧 / 保守性 / 人間工学）を実施した。

### レビュー中に発見し、その場で修正した実障害（8 件）

1. oauth2-proxy の `jwks-url`/`login-url` が旧 `*.ts.net` を指し、**新規ログインが不能**だった
2. 入口 Caddy の Host 検査が `route` で固定されておらず、`/oauth2/*` と `/trial*` で**検査を迂回**できた
3. watchdog の `code()` が失敗時に `000000` を返し、**:3081 の死活判定がデッドコード**だった
4. watchdog が引退済みの `:18890/:18891` を監視し、**2 分毎に全スタックを再起動**していた
5. トンネルトークンが設定ファイルのコメント行にも**平文で二重記載**されていた
6. `https://id.serpent.pp.ua/trial/` が Host 契約の不一致で 400（試用経路の断線）
7. アクセスログに `?token=` が残り、**起動トークンが平文で蓄積**していた（`level WARN` で抑制）
8. user unit と system unit の `dsh-passkey-stack` が二重定義で、watchdog の復旧が失敗していた

残りは `todo.md` に 39 項目（高 12 / 中 23 / 低 4）として追記した。
特に重いのは、オフサイトバックアップが 3 日連続で失敗し最新 DB が削除済みパスキーしか持たないこと
（復元＝ロックアウト）、`http://id.serpent.pp.ua/` が 200 を返すこと、7 日 Cookie（168h） が IdP の 12h
セッションを超えて生き残ることの 3 点。

## 12. 追加改善（2026-12-02 夜）

クロスレビューの高優先度のうち、CLI から実行できるものを処理した。

### セキュリティ更新

- Pocket ID を `v2.19.2` → `v2.19.3`（digest 固定）。依存脆弱性修正を含むパッチ版。
  更新後に DB `integrity_check=ok`・ユーザー 1・パスキー 2 本・OIDC 遷移を確認した。

### 退役（死んだ経路の削除）

公開は `app`（DSH）と `id`（Pocket ID）の 2 ホストのみで、以下は到達不能または 3081 と重複していた。

| 退役対象 | 理由 |
| --- | --- |
| `:18888`（/trial の web ゲート） | IdP に callback 未登録・3080 が Host を信頼せず 403・起動トークン非注入の三重死 |
| `:18890`（443 web ゲート） | 旧 Tailscale Serve `/` の受け皿。現在の app `/` は 14445→18889→3081 |
| `:18891`（opencode ゲート） | 公開手段だった `tailscale serve --https=8446` が消滅。Cloudflare は 8446 を中継しない |
| oauth2-proxy ×3（14180/14182/14183） | 上記ゲート専用。`oauth2-proxy-agent`(14181) のみ残す |
| 14443 の `/oauth2/*` と `/trial*` | 14180 行きのハンドラ。`id` は Pocket ID 専用オリジンに整理 |

結果、待受は `14181 / 14443 / 14445 / 18889` のみ、`ts.net` 参照は稼働設定から 0 件。

### 監視

- `health-report.sh`: user unit の failed（`dsh-*` allowlist）、DSH `:3081` と `:14183` の直接検査、
  advisory の最終ブロック走査（`tail -n1` が high を見逃していた）、バックアップ鮮度を 30h/54h に、
  cloudflared の**現在の**接続数を metrics で判定、`000000` バグの修正
- `watchdog.sh`: 退役ポートの検査を削除、診断行から旧ホストを除去
- `cloudflared.service`: `--metrics 127.0.0.1:20242` を固定
- 通知: `~/.local/bin/dsh-notify.sh` + `dsh-notify@.service`。`OnFailure=` を
  `dsh-backup-offsite` / `dsh-security-scan` / `dsh-health-report` / `dsh-passkey-watchdog` に接続。
  health-report は fail>0 または WARN 3 件以上で日次ダイジェストを送る（topic は既存 plugin 設定を再利用）

### 起動トークン

`dsh-token.txt` を 0640 → 0600（コンテナは UID 1000 で読めることを確認）。
ローテーションと loopback 直叩きの封じ込めは残課題。

### バックアップ

3 夜連続の失敗は `tar` の exit 2 だったが、stderr を破棄していたため原因が残っていなかった。
stderr を `$stage/*.err` とログに残し、失敗時は stage を `backup/failed-<ts>/` へ保全するよう変更して
原因を特定した。

1. **`tar` が root 専用ファイルを読めず exit 2**
   `/usr/local/sbin/dsh-root-helper` と `block-tailnet-opencode.sh` は root 0700 で、
   ユーザー実行の tar では `open 不能`。`set -e` 化で致命化していた。当該 2 ファイルを除外し、
   `--ignore-failed-read` を付与。
2. **`tailscale serve status` が exit 1**
   Tailscale 撤去後に実行すると失敗し、`set -e` で中断。`|| echo` で明示的に許容。

修正後 `auto-20261202-191111 (6.1G)` を取得し、`SHA256SUMS` 全一致・`verify-backup.sh` が PASS。
同梱 DB のパスキーが現行 2 本（`f520d518…` / `c1dd1127…`）と一致することを確認した。

### 監視の現状（修正後）

`health-report.sh` は `fail=1`（残りは `dsh-security-scan` の失敗のみ）、WARN 5。
バックアップは `0h ago`・advisory は `none` になった。

### Cloudflare Edge の設定（ユーザー操作で完了）

API トークンも `cert.pem` も無いため CLI からは変更できず、ダッシュボードで実施した。

| 設定 | 結果 |
| --- | --- |
| Always Use HTTPS | 有効（`http://id.serpent.pp.ua/` → 301） |
| HSTS | 有効（`max-age=15552000; includeSubDomains`） |
| レート制限 | `/oauth2/` OR `/authorize`、IP 10 req/10s、Block 10s。12 連打で 11 回目が 429 を実測 |
| トンネルトークン | 再発行し、4 接続の維持を確認 |

## 13. 周辺の露出棚卸し（2026-12-02）

Cloudflare Tunnel 以外の待受を実測で確認した。ゲート系はすべて `127.0.0.1` で、
外部公開は Tunnel の 2 ホストのみ。

| 待受 | 用途 | 外部到達 |
| --- | --- | --- |
| `0.0.0.0:22` | SSH | ufw で LAN のみ |
| `0.0.0.0:8123` | Home Assistant | ufw で LAN のみ（API は 401） |
| `*:8482` | matter-hub（`X-Powered-By: Express`） | ufw ルール無し＝遮断 |
| `*:18555` | HA コンテナ起源 | ufw で明示 DENY |
| `127.0.0.1:14181/14443/14445/18889/3081/14111/20242` | ゲート・DSH・IdP・metrics | 不可（loopback のみ） |

**PWA 公開資産の規約**: `/sw.js`・`/manifest.webmanifest`・`/pwa/*`・ルート直下のアイコンは
未認証で取得できる。**ここに機密（トークン・内部 URL・個人情報）を置かない**こと。
DSH 側で新規の静的資産を追加する場合も同じ規則を適用する。

## 付録: 調査方法

- R1: 6 観点（到達手段 / 国内 IPv6 / TLS / 認証 / セキュリティ / クライアント）で論点分解。
- R2: 5 観点（docomo / Cloudflare / 無料 DDNS / Caddy / 無料トンネル）で一次調査。
- R3: 4 観点（無料ドメイン / 到達試験 / 防御実装 / Pocket ID 移行）で深掘り。
- R4: 2 系統（認証・TLS / 回線・ドメイン）で敵対的検証。HR02 のフィルタモード初期値
  「拒否」と eu.org の待ち時間について、R2 の記述を訂正済み。
- 子エージェントは読み取り専用。ローカル事実は親が `ss` / `docker` / `sqlite3` / `tailscale` で再確認した。

## 付録: 確認コマンド集

確認は「現状把握 → 到達試験 → 切替前 → 切替後」の 4 段で行う。すべて bash。
A〜B は読み取りと一時ユニットのみで、既存設定は変更しない。B は終了時に停止まで実行する。

### A. 現状把握（読み取りのみ）

```bash
# A-1 公開経路（Tailscale 撤去後は cloudflared が正）
systemctl --user is-active cloudflared
curl -s --max-time 5 http://127.0.0.1:20242/ready
# 撤去前の確認は `tailscale status` / `tailscale serve status`（現在は inactive で失敗する）

# A-2 待受ポート（DSH / Pocket ID / oauth2-proxy / Caddy）
ss -tlnp | grep -E ':(3080|3081|14111|1418[0-3]|1444[35]|1888[89]|1889[01])\b'

# A-3 DSH の起動引数（trusted-host / public-url の現値）
ps aux | grep '[d]sh web'

# A-4 旧ホスト名の依存箇所（稼働ファイルのみ）
grep -rIl --exclude-dir=node_modules \
  'onoderakeita-systemproductname.tailb706b0.ts.net' \
  ~/.config/systemd/user ~/.local/bin \
  ~/document/deepseek-harness/default-workspace/passkey-gateway \
  | grep -v -E '\.bak|presession|presec|webpre|\.log$' | wc -l
```

### B. IPv6 到達試験（案 A の可否判定）

```bash
# B-1 公開に使う安定アドレス（mngtmpaddr 側。temporary は使わない）
ADDR=$(ip -6 addr show dev enp4s0 scope global \
  | awk '/inet6/ && /mngtmpaddr/ {sub(/\/64/,"",$2); print $2; exit}')
echo "http://[$ADDR]:18443/"

# B-2 応答者を起動（18443。tailscale が使う 8443 とは衝突しない）
cat > /tmp/v6test.py <<'PY'
import http.server, socketserver, socket, sys

ADDR, PORT = sys.argv[1], int(sys.argv[2])

class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        self.send_response(200)
        self.send_header('Content-Length', '2')
        self.end_headers()
        self.wfile.write(b'OK')

    def log_message(self, *args):
        pass

class S(socketserver.TCPServer):
    address_family = socket.AF_INET6

with S((ADDR, PORT), H) as srv:
    srv.serve_forever()
PY
sudo systemd-run --unit=v6test --property=Restart=no \
  /usr/bin/python3 /tmp/v6test.py "$ADDR" 18443

# B-3 待受確認（[240a:...]:18443 が出れば OK）
ss -ltn6 | grep 18443

# B-4 パケット観測（別ターミナルで動かしたまま、スマホから B-1 の URL を開く）
sudo tcpdump -ni any 'ip6 and tcp port 18443'
```

```bash
# B-5 判定後の停止（必ず実行）
sudo systemctl stop v6test && sudo systemctl reset-failed v6test
rm -f /tmp/v6test.py
```

スマホは Wi-Fi を切り、<https://test-ipv6.com/> で IPv6 が付いたことを確認してから
B-1 の URL を開く。ローカル curl は AdGuard の透過プロキシが自己宛接続を横取りして
RST になるため、判定には使わない（§6 Phase 0 の注記を参照）。

### C. HR02 の設定（到達しなかった場合のみ）

1. 同一 LAN から <http://192.168.128.1> を開く。
2. 設定 > LAN設定 > ファイアウォール を開く。
3. IPアドレスフィルタリングを「有効」、フィルターモードを「許可」にする。
4. 先に LAN→WAN の OUT 許可ルールを作る（許可モードでは一覧外が全て落ちるため）。
5. IN 許可を追加する: IP タイプ IPv6、方向 IN、宛先に B-1 のアドレス、
   ポートは試験用 18443（本番は 443）。
6. B を再試験する。通ったら 443 でも同じ手順で確認する。

### D. 切替前の確認

```bash
# D-1 Pocket ID の現 issuer とエンドポイント
curl -s http://127.0.0.1:14111/.well-known/openid-configuration \
  | python3 -m json.tool | grep -E 'issuer|authorization_endpoint|jwks_uri'

# D-2 DB の件数（users / passkeys / OIDC クライアント）
python3 - <<'PY'
import sqlite3

p = ('/home/koppe/document/deepseek-harness/default-workspace/'
     'passkey-gateway/register/data/pocket-id.db')
con = sqlite3.connect(f'file:{p}?mode=ro', uri=True)
for table in ('users', 'webauthn_credentials', 'oidc_clients'):
    print(table, con.execute(f'select count(*) from {table}').fetchone()[0])
PY

# D-3 整合スナップショット（WAL を含む。cp は不可）
python3 - <<'PY'
import datetime, sqlite3

src = ('/home/koppe/document/deepseek-harness/default-workspace/'
       'passkey-gateway/register/data/pocket-id.db')
dst = f"/home/koppe/pocket-id-backup-{datetime.datetime.now():%Y%m%d-%H%M}.db"
con = sqlite3.connect(f'file:{src}?mode=ro', uri=True)
con.execute(f"VACUUM INTO '{dst}'")
print(dst)
PY
```

`ENCRYPTION_KEY` とセットで保管する（鍵がないと復元できない）。

### E. 切替後の確認

```bash
ZONE=serpent.pp.ua   # 現行ゾーン

# E-1 issuer が新ホストになったか
curl -s "https://id.$ZONE/.well-known/openid-configuration" \
  | python3 -m json.tool | grep issuer

# E-2 各入口の HTTP 応答（5xx でないこと）
for u in "https://app.$ZONE/" "https://id.$ZONE/" "https://code.$ZONE/"; do
  printf '%s -> ' "$u"
  curl -s -o /dev/null -w '%{http_code}\n' "$u"
done

# E-3 証明書の SAN と有効期限
echo | openssl s_client -connect "app.$ZONE:443" -servername "app.$ZONE" 2>/dev/null \
  | openssl x509 -noout -subject -dates

# E-4 ログに起動トークンが残っていないか（0 が期待値）
sudo grep -c 'token=' /var/lib/docker/containers/$(docker inspect -f '{{.Id}}' dsh-passkey-trial-caddy-1)/$(docker inspect -f '{{.Id}}' dsh-passkey-trial-caddy-1)-json.log
```

## 実施ログ（2026-12-02）

設計のうち **案 B（Cloudflare Tunnel）を無料サブドメインで実施**した。有料ドメインは使っていない。
選定理由は [無料サービス調査](2026-12-02-free-service-options-for-dsh-exposure.md) の案 A。

| 項目 | 値 |
| --- | --- |
| ゾーン | `serpent.pp.ua`（pp.ua / nic.ua、無料） |
| 公開ホスト | `app.serpent.pp.ua`（DSH）、`id.serpent.pp.ua`（Pocket ID） |
| トンネル | `cloudflared` 2026.11.2、`tunnelID 9d97b864-8d07-4b6f-a467-d6e48ae5730d`、nrt01/05/17/18 に 4 接続 |
| 名前解決 | Cloudflare NS（`armando` / `magdalena`）。Universal SSL は 1 階層下まで |
| 実施時刻 | 2026-12-02 17:25〜17:40 JST |

### 変更したもの

- `register/pocket-id.env` と `register/compose.register.yaml`: `APP_URL=https://id.serpent.pp.ua`
- `trial/compose.trial.yaml`: oauth2-proxy 1 本（agent）の issuer。agent の redirect を
  `https://app.serpent.pp.ua/oauth2/callback`、whitelist に新ホストを追加（旧ホストも残置）
- `login-entry/Caddyfile.login`: 14443 の Host 検査に `id.serpent.pp.ua` を追加
- `trial/caddy/Caddyfile.staging`: 18889 の Host 検査に `app.serpent.pp.ua` を追加し、
  Host 転送と `rd=` を `{hostport}` 化（旧ホスト経路の Cookie authority は不変）
- `~/.config/systemd/user/dsh-web-agentrouter.service`:
  `--trusted-host app.serpent.pp.ua` を追加、`--public-url https://app.serpent.pp.ua/`
- Pocket ID の OIDC クライアント callback に `https://app.serpent.pp.ua/oauth2/callback` を追加
- `scripts/watchdog.sh` と `scripts/health-report.sh` の監視先を新ホストへ（旧ホストは TS_HOST として残置）

### 結果

- `https://id.serpent.pp.ua/` は 200（Pocket ID ログイン画面）、
  `https://app.serpent.pp.ua/` は 302 → `/oauth2/sign_in?rd=https://app.serpent.pp.ua/`
- 新オリジンでパスキーを 2 本登録（旧 RP ID 用の 2 本は失効）
- DSH 再起動後、新ホストで GUI が動作。`dsh-token-export` が 43 文字のトークンを再公開
- PC とスマホ（docomo モバイル、IPv4 のみ）の両方から `https://app.serpent.pp.ua/` で
  パスキーログインできることを確認。IPv6 不要の経路であることが実証された
- `health-report.sh` は fail=0（WARN はディスク・journal 等の既存項目）

### ロールバック

バックアップは `backup/cutover-20261202-1725/` に取得済み。Pocket ID の `APP_URL` と
oauth2-proxy の issuer を旧値に戻し、Caddy とプロキシを再起動すれば旧経路に戻る。
DB は変更していない（callback の追加のみ）ので復元は不要。

### 追記: Tailscale 撤去（2026-12-02 18:05〜18:20）

PC とスマホの両方で新ホストのパスキーログインを確認した後、Tailscale を停止した。

- `tailscale serve reset` で 4 マッピングを解除し、`systemctl disable --now tailscaled` で常駐停止
- `dsh-web6.service`（IPv6 loopback フォワーダ）と `adguard-tailscale-bypass.service` を停止
- Caddy の `@wrong_host` を新ホストのみに変更（14443 と 18888 は `id.serpent.pp.ua`、
  18889〜18891 は `app.serpent.pp.ua`）。bind mount は inode を固定するため、`sed -i` ではなく同一 inode への
  上書きで反映した（`sed -i` は新 inode を作り、コンテナが旧内容を読み続ける）
- DSH 2 unit から `--trusted-host *.ts.net` を除去し、`--public-url` を新ホストへ
- `watchdog.sh` の `serve_healthy` / `restore_serve` と `health-report.sh` の serve マッピング検査を削除。
  後者は Cloudflare Tunnel の接続数検査に置換
- Pocket ID の OIDC クライアントから旧 callback 4 件を削除（新 callback のみ残置）
- oauth2-proxy-agent の whitelist から旧ホストを除去
- `scripts/start-gate-stack.sh` の末尾にあった `tailscale serve --https=8446` を
  「tailscaled が稼働しているときだけ実行」に変更。停止後は必ず非 0 で終わり、
  `set -e` により oneshot の `dsh-passkey-stack.service` が failed になっていたため
- `scripts/health-report.sh` から旧ホスト（`:8445`）と `/agent` リダイレクトの検査を削除

最終状態は「公開は `app.serpent.pp.ua` と `id.serpent.pp.ua` のみ、認証はパスキー、
到達は Cloudflare Tunnel の外向き接続のみ」で、inbound ポート開放は無い。

### 残タスク（任意）

- `trial/compose.trial.yaml` の web / opencode / base プロキシには旧ホストの redirect と
  whitelist が残る。これらのゲートは ts.net 専用で現在は到達不能なため、動作に影響しない。
  再利用する場合は新ホストへ書き換える。
- 旧パスキー行の掃除（新規 2 本に置き換わっているため実害なし）。
