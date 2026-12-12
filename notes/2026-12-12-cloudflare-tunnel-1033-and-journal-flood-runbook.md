---
type: Note
title: "Cloudflare Tunnel Error 1033 とユーザージャーナル欠損の調査・復旧記録"
description: "2026-12-12 の Cloudflare Tunnel Error 1033・pc-cli 502 と fan-control / otelcol のログ消失対応を記録する"
tags:
  - cloudflare-tunnel
  - journald
  - fan-control
  - otelcol
  - troubleshooting
generated:
  by: "gemini"
  at: "2026-12-12T19:40:00+09:00"
status: "approved"
---

## 概要

2026-12-12 18:24 JST 頃に Kubuntu 環境で発生した Cloudflare Tunnel の
`Error 1033` および同時期の `pc-cli status` 失敗（`502 upstream_invalid_response`）の
調査結果と、調査中に判明した `journalctl --user` のログ消失原因および恒久対策を記録する。

## Kubuntu 上の 2 系統の `cloudflared` 構成

本ホストには用途の異なる 2 本の `cloudflared` プロセスが稼働している。

| 系統 | 起動元 | 設定・ログ | メトリクス確認先 |
| --- | --- | --- | --- |
| DSH / `pc-bridge` 用 | `~/.config/systemd/user/cloudflared.service` | `~/.cloudflared/config.yml`（`protocol: http2`） | `http://127.0.0.1:20242/ready` |
| T3 Code リレー用 | T3 Code 子プロセス（`t3code` → `t3` → `cloudflared`） | `~/.t3/userdata/logs/relay-client.ndjson` | `--metrics 127.0.0.1:0`（`ss -tlpn` で特定） |

## 事象 1: `Error 1033` と `pc-cli` `502` の時系列（事実）

- `18:23:29 JST`: `systemd-resolved[480]` が Tailscale MagicDNS（`100.100.100.100`）に対して
  `Using degraded feature set UDP instead of UDP+EDNS0` を記録。
- `18:24:32`〜`18:28:41 JST`: ブラウザ側で `Error 1033` が発生。同時刻、外部からの
  `pc-cli status` も `error (502): "upstream_invalid_response"` を返し続けた
  （`18:24:52` / `18:27:38` / `18:28:41`）。
- `18:26:57 JST`（`09:26:57.448Z`〜`09:26:57.453Z`）: T3 Code リレー用 `cloudflared`
  （旧 PID `3985689`、`protocol: "auto"`）に対し、T3 Code の管理処理が `Relay client stopped`
  → `SIGKILL` を発行して停止し、直後に PID `243417` を **`--protocol http2`** 付きで再起動。
  カーネルログ・`systemd-oomd` ともに OOM Kill 記録はゼロ。
- `18:26:59`〜`18:27:02 JST`: PID `243417` が `connIndex=0..3` の 4 本を登録完了
  （`nrt18` / `nrt01` / `nrt09` / `nrt17`、`readyConnections: 4`）。
- `18:30`〜`18:32 JST`: `Error 1033` および `pc-cli status` の双方が復旧。

### 未確定点

`18:24` 台の最初の引き金がローカル経路（`adguard-cli` / UDP）か Cloudflare 東京エッジ
（`nrt*`）側の一時異常かは、`cloudflared.service` のユーザージャーナルがローテーションで
消失していたため PC 側ログだけでは確定できなかった。

## 事象 2: `journalctl --user` のログ消失原因と対策

調査時に `journalctl --user -u cloudflared` と `pc-bridge-mcp` が `-- No entries --` に
なっていた原因を調べたところ、ユーザージャーナル（`498M`）が以下の高頻度ログで押し流されていた。

- `flatpak`（`fan-control.service`）: **直近 5 分で 142,500 行（毎秒約 475 行）**
- `otelcol`（`otelcol.service`）: 直近 5 分で 220 行
- `jarvis-event`: 直近 5 分で 209 行

### 原因 A: `fan-control.service`（Flatpak `--cli`）の無限エラー出力

`~/.config/systemd/user/fan-control.service` が TTY なしの systemd 環境で
`io.github.wiiznokes.fan-control --cli` を起動しており、
`[ERROR fan_control::cli] can't read keyboard: Failed to initialize input reader` を
無限ループで `journal` へ出力していた。

#### 実施した対策と Flatpak 特有の罠

1. `~/.config/systemd/user/fan-control.service.d/quiet.conf` を作成し、
   `StandardOutput=null` と `StandardError=null` を設定して `daemon-reload` + `restart` を実行。
2. **罠（再発防止知見）**: Flatpak は実体を別の一時スコープ
   （`app-flatpak-io.github.wiiznokes.fan\x2dcontrol-<id>.scope`）で動かすため、
   `systemctl --user restart fan-control.service` だけでは旧インスタンス（PID `136737` /
   instance `256910661`）が停止せず二重起動・ログ出力を継続した。
3. `flatpak ps | grep fan-control` で旧インスタンスを確認し、
   `systemctl --user stop 'app-flatpak-io.github.wiiznokes.fan\x2dcontrol-256910661.scope'` で
   旧スコープを明示停止した。

### 原因 B: `otelcol.service` の 5 秒ごと再起動ループ

`/etc/systemd/system/otelcol.service` が参照する `/etc/jarvis/otelcol-config.yaml` は、
Grafana Cloud 用の環境変数（`GRAFANA_CLOUD_OTLP_ENDPOINT` / `GRAFANA_CLOUD_AUTH`）が
未供給のときに fail-closed で起動を拒否する設計（P0-7）になっており、`RestartSec=5` で
再起動ループを繰り返していた。

- 対策: 認証情報を供給するまでの間、`sudo systemctl disable --now otelcol.service` で停止。
- 復元: 環境変数設定後に `sudo systemctl enable --now otelcol.service` を実行する。

## 検証結果（2026-12-12 19:34 JST）

- 直近 30 秒のユーザージャーナル出力: `flatpak` **0 件**、`otelcol` **0 件**
  （残存は `jarvis-event` 22、`systemd` 14、`dsh-token-export.sh` 3、`adguard-cli` 1 のみ）。
- `flatpak ps | grep fan-control`: `quiet.conf` 適用済みの単一インスタンス（`1108773487`）のみ稼働。
- `cloudflared.service`（DSH 用）: `readyConnections: 4` で正常稼働。

## 参照

- [Cloudflare One Docs - Common errors (Error 1033)][cf-one-1033]
- [Cloudflare Support Docs - Error 1033][cf-sup-1033]

[cf-one-1033]: https://developers.cloudflare.com/cloudflare-one/networks/connectors/cloudflare-tunnel/troubleshoot-tunnels/common-errors/
[cf-sup-1033]: https://developers.cloudflare.com/support/troubleshooting/http-status-codes/cloudflare-1xxx-errors/error-1033/
