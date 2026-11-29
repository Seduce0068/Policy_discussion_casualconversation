---
type: Report
title: "Home Assistant の SwitchBot / Echo 接続: 現状調査とセットアップ手順"
description: "既存 HA 2026.10.4 の実測と並列調査で、SwitchBot と Echo の接続経路・前提条件・ブロッカーを整理した報告"
tags:
  - home-assistant
  - switchbot
  - alexa
  - iot
generated:
  by: "deepseek-harness (swarm-research + swarm-coding / swarm-unlimited)"
  at: "2026-11-29T18:24:05+09:00"
status: "draft"
---

## 結論

Home Assistant は既に稼働中だが、SwitchBot と Echo の接続は**未完了**である。
接続に必要な認証情報と対象デバイスの存在が確認できていないため、本報告では
ローカル環境の故障箇所を特定し、一次情報に基づく実行手順と判断基準を確定した。

- **HA**: Docker コンテナ `homeassistant`（2026.10.4）が 2026-11-22 から稼働、
  `http://localhost:8123/` は HTTP 200。
- **SwitchBot**: 公式 BLE / Cloud / Matter の 3 経路が存在する。本環境では
  Bluetooth スタックに設定欠落があり、BLE 経路は現状利用できない。
- **Echo**: 有料の [Home Assistant Cloud](https://www.home-assistant.io/cloud/)（31 日無料）
  が最も確実。無料経路は [Matter bridge](https://riddix.github.io/home-assistant-matter-hub/)
  だが、対応デバイス種別とペアリング条件に制約がある。
- **ブロッカー**: SwitchBot の Open Token / Secret Key、Echo 側の Amazon アカウント
  連携、および実機の有無はユーザー確認が必要。秘密情報をチャットへ貼ることは禁止。

## 調査範囲と除外範囲

- 対象: ホスト `<host>`（Ubuntu 26.04.1 LTS）、
  HA コンテナ設定ディレクトリ `<home>/homeassistant`、HA 2026.10.4。
- 情報源: 親エージェントの実行時観測、公式ドキュメント
  （home-assistant.io / contributors.home-assistant.io / esphome.io / SwitchBot サポート /
  Amazon Developer）、GitHub の一次ソース、コミュニティの再現報告。
- 除外: 実機 SwitchBot / Echo の操作、アカウントへのログイン、トークン値の取得、
  コンテナの再作成、設定変更の適用。これらは認証情報またはサービス停止を伴う。

## 確認済み事実（ローカル実測）

### 環境と登録済みインテグレーション

| 項目 | 観測結果 |
| --- | --- |
| OS / カーネル | Ubuntu 26.04.1 LTS / 7.x 系（詳細は丸め） |
| BlueZ / bluetoothd | 5.85 / active |
| Bluetooth アダプタ | hci0 = Edimax USB（MAC は `<adapter-mac>` に置換） |
| HA バージョン | 2026.10.4 |
| コンテナ | `homeassistant`、host ネットワーク、再起動方針 `unless-stopped` |
| 待受 | `0.0.0.0:8123` と `[::]:8123`、`root=200` / `api=401` |
| 登録済み統合 | sun, bluetooth, go2rtc, analytics, backup, thread, shopping_list, met, radio_browser, google_translate |
| SwitchBot / Alexa | 未登録。組み込みコンポーネントは `switchbot` / `switchbot_cloud` / `alexa` / `emulated_hue` / `matter` が存在 |
| HACS カスタム統合 | `custom_components` なし（Alexa Media Player 未導入） |

`configuration.yaml` は `default_config`、テーマ include、automation/script/scene include、
`http` の `ip_ban_enabled: true` と `login_attempts_threshold: 5` のみで、
SwitchBot / Alexa の記述はない。`secrets.yaml` のキーは 1 件のみで、キー名は `some_password`。

### Bluetooth スキャナエラーの根本原因

`home-assistant.log` には 2026-11-22 19:44:34 から 2026-11-29 18:12:45 まで
`ERROR [habluetooth.scanner] hci0 (...): Failed to force stop scanner` が **2005 件**記録されている。
開始時刻は現在のコンテナ起動時刻と一致する。

コンテナの設定を確認すると、[HA の Bluetooth ドキュメント](https://www.home-assistant.io/integrations/bluetooth/)
が必須とする以下条件が欠けている。

| 必須項目 | 現状 |
| --- | --- |
| `cap_add: NET_ADMIN` / `NET_RAW` | `CapAdd=null`（未付与） |
| `/run/dbus:/run/dbus:ro` マウント | `Binds` は `<home>/homeassistant:/config` のみ |
| BlueZ >= 5.43（推奨 5.63 以上） | 5.85（満たす） |
| カーネル >= 5.15.62 | 7.x 系（満たす） |

さらにホストで `bluetoothd` が hci0 を所有しており、コンテナ側との競合も考えられる。
`hcitool lescan` の `Operation not permitted` は、HA が D-Bus 経由で BlueZ を使うため
直接の障害ではない（レガシー診断ツールの制限）。

受動スキャンでは SwitchBot らしきデバイスは検出されなかった。LAN の近傍には
Espressif 製 OUI のデバイスが数台あるが、
Amazon 製 OUI のデバイスは確認できず、Echo の存在は**未確認**である。

## SwitchBot の接続経路

[SwitchBot 公式](https://blog.switch-bot.com/switchbot-x-home-assistant-the-official-setup-tips-guide-you-asked-for-3/)
は BLE / Cloud / Matter の 3 経路を提示している。

| 経路 | 必要なもの | 利点 | 制約 |
| --- | --- | --- | --- |
| BLE | 動作する Bluetooth と対象デバイス | クラウド不要・ローカル制御 | 本環境の Bluetooth 要修正。暗号化デバイスは鍵 ID と暗号鍵が必要 |
| Cloud | Hub と Open Token / Secret Key | アカウント内のデバイスを一括追加 | クラウド依存。センサーは 600 秒ポーリング、10,000 req/日 |
| Matter | Matter 対応ハブまたは単体 Wi-Fi デバイス | ローカル横断制御 | 対応デバイスとハブの組み合わせに制限 |

[SwitchBot Cloud](https://www.home-assistant.io/integrations/switchbot_cloud/) は UI の
config flow のみで、YAML 設定は削除済み。トークン取得はアプリの
Profile > Preferences > About > App Version を連続タップし、Developer Options から
Get Token を選ぶ。アプリ v9.0 以上で 10 回、古い版では 5〜15 回と案内が異なる。
Secret Key はアプリ v6.14 以降で表示される。

Webhook は掃除機と漏水／接触／人感／在室センサーで使われるが、
[公式ドキュメント](https://www.home-assistant.io/integrations/switchbot_cloud/) によれば
HA が外部到達可能な `external_url` または Home Assistant Cloud の cloudhook が必要で、
SwitchBot 側が受け付ける webhook URL は 1 つだけである。
2026.7 以降、webhook を受信したデバイスはポーリングが停止する。

Hub 2 / Hub 3 は Cloud 統合ではセンサー値の取得のみで制御は不可。
赤外線家電の状態は HA が送信した直前のコマンドから推論され、実状態と一致しない場合がある。

### トークンの取り扱い

[SwitchBot API v1.1](https://github.com/OpenWonderLabs/SwitchBotAPI) は
Open Token と Secret Key に加え、リクエストごとの HMAC-SHA256 署名
（`sign` / `t` / `nonce`）を要求する。トークンはアカウント全体のプロフィールと
全デバイスへの広い権限を持ち、公式に細分化された権限範囲は示されていない。
[公式サポート](https://support.switch-bot.com/hc/en-us/articles/12822710195351-How-to-Obtain-the-Token-and-Key-for-Developers-in-SwitchBot-App)
はログアウト／再ログインでトークンが更新され有効期限は約 1 時間と記載するが、
長期利用時の失効挙動は未確定のため、401 時は再取得と HA の reauth フローで対応する。
HA の reauth は新しい token / secret をフォームで受け取り、`list_devices()` で検証する。

SSO（Google ログインなど）非対応は、Cloud API ではなく
[SwitchBot Bluetooth 統合の暗号鍵取得](https://www.home-assistant.io/integrations/switchbot/)
について明記されている。Cloud 側の SSO 可否は未確認である。

## Echo の接続経路

| 経路 | コスト | 必要なもの | 評価 |
| --- | --- | --- | --- |
| Home Assistant Cloud | 月 6.50 USD / 年 65 USD、31 日無料 | Nabu Casa アカウント | 公式・確実。ポート解放不要 |
| Alexa Media Player | 無料 | HACS 導入、Amazon 認証、2SV の authenticator key | 非公式 API。`v5.23.0`（2026-11-26）で保守中 |
| Matter bridge | 無料 | Matter 対応 Echo、HAMH 導入、UDP 5540 | 対応種別と台数に制限 |
| Emulated Hue | 無料 | 組み込み統合 | ライト／スイッチ向け。Alexa 互換性は低下 |

[Alexa Smart Home 公式ドキュメント](https://www.home-assistant.io/integrations/alexa.smart_home/)
によれば、Cloud 経由でも実際の連携は Alexa 側スキルの有効化、アカウント連携、
音声によるデバイス検出など複数ステップを要する。
Home Assistant Cloud は 2026-12-02 に "Home Assistant Link" へ改名予定である。

Alexa Media Player は [README](https://github.com/alandtse/alexa_media_player) で
非公式 Alexa API であることが明記され、Amazon がいつでもアクセスを遮断しうる。
2 段階認証は認証アプリのキー（52 文字のシード）が必要で、OTP のみでは設定できない。
認証 cookie は `/config/.storage` に保存され、認証情報を含むため共有してはならない。

無料経路の [home-assistant-matter-hub](https://github.com/RiDDiX/home-assistant-matter-hub)
は、2026 年 1 月に終了した元プロジェクトの保守された後継で、安定版 v2.1.0（2026-11-25）
が公開されている。ただし HA 2026.10 との互換性は一次情報で確認されていない。
Alexa は UDP 5540 のブリッジとしか確実にペアリングせず、約 80〜100 デバイスで
ペアリングを拒否する例がある。未認証ブリッジのため一部 Echo では GS014 で停止する。

## 推奨手順

### ユーザーが用意するもの

1. SwitchBot アプリに登録したアカウントと、対象デバイスが登録済みの Hub。
2. アプリの Developer Options から取得した Open Token と Secret Key。
3. Echo を control したい場合、Amazon アカウントと Matter 対応 Echo の有無。
4. 有料 Cloud を使うか、無料 Matter bridge を使うかの判断。
5. HA Web UI へログインできるアカウント（設定は UI が主経路）。

### SwitchBot Cloud の追加

1. [HA の Backup](https://www.home-assistant.io/common-tasks/general/backups/) で
   Manual backup を作成し、emergency kit を別保管する。
2. Settings > Devices & services > Add integration から `SwitchBot Cloud` を選ぶ。
3. 表示されたフォームにトークンとシークレットキーを**直接**入力する。チャットや
   ファイルへ書き出さない。`secrets.yaml` 経由の公式手順は確認できない。
4. 設定ファイルを変更した場合は
   `docker exec homeassistant python -m homeassistant --script check_config --config /config`
   で検証する。
5. 再起動は UI（Settings > System > 電源アイコン）または `docker restart homeassistant` で行う。
   DB 保護のためコンテナ作成時に `stop_grace_period: 60s` を設定するのが望ましい。

### Bluetooth（BLE 経路を使う場合のみ）

コンテナを再作成する際に、以下を追加する。設定ディレクトリの bind mount と
`TZ=Asia/Tokyo`、`--network host`、`--restart unless-stopped` は維持する。

```yaml
cap_add:
  - NET_ADMIN
  - NET_RAW
volumes:
  - <home>/homeassistant:/config
  - /run/dbus:/run/dbus:ro
```

再作成後もエラーが続く場合は、ホストの `bluetoothd` との所有権競合、
Docker の既定 AppArmor プロファイルによる D-Bus 拒否、
あるいは ESPHome Bluetooth proxy の利用を検討する。
`hcitool` ではなく `bluetoothctl` と D-Bus 疎通で確認する。

### Echo（Cloud 経路）

1. Nabu Casa で Home Assistant Cloud の 31 日トライアルを開始する（クレジットカード不要）。
2. HA の Settings > Devices & services から Alexa を有効化し、公開するエンティティを選ぶ。
3. Alexa アプリで Home Assistant スキルを有効化し、アカウントを連携する。
4. 「Alexa、デバイスを検出して」と話して検出を完了する。

## セキュリティ上の注意

- [HA のセキュリティ方針](https://www.home-assistant.io/security/) はログイン済みユーザを
  すべて信頼し、権限昇格を脆弱性として扱わない。管理者権限は信頼できる人に限定する。
- [カスタム統合](https://contributors.home-assistant.io/security/how-it-works/) は Core と
  同じプロセスで全権限を持つ。Alexa Media Player の導入は管理者の信頼判断である。
- `secrets.yaml` は値を暗号化しない。ファイル権限とバックアップ管理が唯一の保護である。
- `8123` は全インターフェースで待ち受けている。直接インターネット公開は避け、
  Cloud トンネル、VPN、またはリバースプロキシ＋TLS を使う。
  リバースプロキシを使う場合は Trust X-Forwarded-For と Trusted proxies を設定する。
- 長期アクセストークンは User profile > Security で作成し、10 年間有効・再表示不可。
  作成直後に安全な場所へ保管する。

## 未確認事項・未解決点

- SwitchBot / Echo の実機が本環境の近傍に存在するか。受動スキャンでは未検出。
- ユーザーが所有する SwitchBot アカウントの認証方式（SSO の可否）。
- Alexa Media Player の Amazon 認証情報と 2SV シードの有無。
- Home Assistant Cloud と Matter bridge のどちらを選ぶかのユーザー判断。
- home-assistant-matter-hub と HA 2026.10.4 の互換性の一次裏取り。
- コンテナ再作成（Bluetooth 権限追加）はサービス停止を伴うため未実施。
- R4-B の敵対検証は修正点をメッセージで受領したが、完全な JSON は保存できていない。
  主な修正（トライアル 31 日、連携 5 ステップ、52 文字シード、80〜100 台は実用値）
  は本文に反映済み。

## エージェント運用の記録

- プロファイル: swarm-unlimited（完全無制限、同時起動上限 80 / 深度 80 /
  トータル起動数制限なし）。
- 使用モデル: `opencode-go/beam-free`（構造化出力・エージェント向け、R2/R3/R4 の大部分）、
  `opencode-go/hy4-flash-free`（本セッション実績あり、ローカル監査と敵対検証）。
  いずれも公式価格 0 USD / 月間上限なしで、従量課金は発生していない。
- 起動数: R2 6 体、R3 4 体、R4 3 体の合計 13 体。同時起動数の実測最大は 7 体。
- 深度: 1（すべて親直轄）。R5 は新規調査の必要性が低いため親判断で省略。
- 停止理由: 未解決点はすべてユーザーの認証情報・実機・方針判断に依存し、
  追加の並列調査では解消できないため。

## 実施結果（2026-11-29）

- SwitchBot Cloud を HA の config flow で登録し、アカウントから 37 エンティティを取り込んだ。
  webhook は外部 URL が無いため無効だが、600 秒ポーリングは動作している。
- 無料の Matter bridge（home-assistant-matter-hub 2.1.0）を Docker の host ネットワークで起動し、
  操作系ドメイン（light / switch / cover / fan / climate / input_boolean）を公開した。
  ロックとセンサー類は意図的に除外している。公開デバイス数は 16。
- bridge の mDNS を LAN インターフェースに限定し、UFW で LAN 送信元に限り
  Matter のポート 5540（UDP/TCP）を許可した。既定の incoming deny が
  ペアリング失敗の原因だった。
- Echo（第 4 世代）とペアリング完了。ログに `Commissioned fabric: Alexa-1 (#1)`
  とサブスクリプション成功を確認した。
- 認証情報はローカルの 0600 ファイルにのみ保存し、チャット・Git・ログには残していない。
- 未実施: Bluetooth コンテナ権限の修正、SwitchBot webhook の外部到達化、
  ロック／センサーの Echo 公開。

## 出典

- [Home Assistant: SwitchBot Cloud](https://www.home-assistant.io/integrations/switchbot_cloud/)
- [Home Assistant: SwitchBot Bluetooth](https://www.home-assistant.io/integrations/switchbot/)
- [Home Assistant: Bluetooth](https://www.home-assistant.io/integrations/bluetooth/)
- [Home Assistant: Alexa Smart Home](https://www.home-assistant.io/integrations/alexa.smart_home/)
- [Home Assistant: Cloud](https://www.home-assistant.io/cloud/)
- [Nabu Casa: Home Assistant Link](https://www.nabucasa.com/link/)
- [Home Assistant: backups](https://www.home-assistant.io/common-tasks/general/backups/)
- [Home Assistant: check_config](https://www.home-assistant.io/common-tasks/container/)
- [Home Assistant: security](https://www.home-assistant.io/security/)
- [OpenWonderLabs: SwitchBotAPI](https://github.com/OpenWonderLabs/SwitchBotAPI)
- [SwitchBot: Home Assistant 対応](https://www.switch-bot.com/pages/home-assistant)
- [alandtse: Alexa Media Player](https://github.com/alandtse/alexa_media_player)
- [RiDDiX: home-assistant-matter-hub](https://riddix.github.io/home-assistant-matter-hub/)
- [Amazon: Matter support](https://developer.amazon.com/docs/alexaplus/smarthome/matter-support)
