---
type: ADR
title: "Echo でのローカル音源再生を Bluetooth A2DP と MPD/HA 統合で実現 (ADR-004)"
description: "Amazon Music 依存をやめ、PC ローカルのトーン音源を Echo で長尺再生する経路と制御面を確定する"
tags:
  - adr
  - echo
  - bluetooth
  - home-assistant
  - mpd
generated:
  by: dsh-agent
  at: "2026-12-11T15:35:00+09:00"
status: approved
---

## ADR-004: Echo でのローカル音源再生を Bluetooth A2DP と MPD/HA 統合で実現

### 状態

承認済み（2026-12-11 実装・実測完了）。16:05 に運用方針を変更し、再生番組の管理・
スケジュールは Muse 側に一任する。PC 側は再生能力のみを保持する（下記「決定の変更」）。

### 背景

- やる気モードは Amazon Music の帯域名検索で曲を選んでいたが、
  2026-12-11 朝は検索が外れ続け、意図しない曲が再生された。
- Amazon Music のリピートは単曲・アルバムとも拒否されるため、
  「9分ごと・曲終了時のみ再再生」という再再生ガードで延命していた。
  これは Amazon Music の再生状態に依存する脆い仕組みである。
- 本人はローカルの音源ファイルで鳴らすことを希望している。
- Echo は DLNA / AirPlay のレンダラーにはならない（実測）。
  SSML の audio タグは最大 240 秒・48kbps の制約があり、長尺の連続再生に耐えない。
- Voice Monkey は日本非対応のため中止済み。

### 決定

1. 音声経路は **Bluetooth A2DP（PC → Echo）** とする。
   Echo を A2DP シンクとして PC にペアリングし、PipeWire のシンクとして扱う。
2. PC 側のプレイヤーは **MPD** とする。sudo 不要の nix profile で導入し、
   ユーザー systemd サービス `mpd-local.service` で 127.0.0.1:6600 を待受、
   出力は PipeWire の既定シンクとする。
3. HA からは **mpd 統合**で `media_player.music_player_daemon` として制御する。
   HA コンテナは host ネットワークのため 127.0.0.1:6600 に到達でき、
   統合は config flow で追加できるため HA の再起動を要さない。
4. トーン音源は **自前生成**する。200Hz 正弦を 50% デューティの方形波で
   オンオフし、帯域周波数をガンマ 40 / ベータ 18 / アルファ 10 / シータ 6 /
   デルタ 2.5 Hz とする（10 分の mp3、128kbps モノラル）。
5. 連続再生は **MPD のリピート**で行う。再再生ガードは不要になる。
6. 停止の扱いは **Bluetooth 切断を停止シグナル**とする。
   Echo 側の音声操作では MPD を直接止められないため、
   停止は HA からのサービス呼び出しを正とする。

### 代替案と不採用理由

- **SSML audio（240 秒上限・48kbps）**: 4 分ごとに継ぎ足す必要があり、
  途切れと停止制御の不確実性が大きい。長尺運用に耐えないため不採用。
- **カスタム Alexa スキル（AudioPlayer）**: 長尺・音声制御・マルチルームに
  優れるが、Alexa 開発者アカウントと公開 HTTPS 配信の整備が必要で工数が大きい。
  本命の長期解として保留し、今回は採用しない。
- **Amazon Music のライブラリへ自前音源を入れる**: 帯域周波数を厳密に指定する
  手段がなく、リピート拒否の制約も残るため不採用。
- **pc-gw へ再生制御を追加**: 制御はできるが再生状態が HA に載らず、
  既存の HA ベースの自動化から使えないため不採用。

### 結果

- 実測（2026-12-11）: Echo-1E7（`E8:4C:4A:6F:65:86`）を Paired / Trusted /
  Connected で確立。`bluez_output.E8_4C_4A_6F_65_86.1` を既定シンクに設定し、
  HA → MPD → PipeWire → Bluetooth → Echo の経路で再生を確認した。
- 生成したトーンの変調周波数は FFT 解析で 40 / 18 / 10 / 6 / 2.5 Hz すべて
  誤差 0.00Hz（期待値一致）を確認した。
- 未解決: Muse 側スケジューラの再再生ガードが Amazon Music を再開すると、
  Echo は BT 入力と Amazon Music を同時に鳴らせないため接続を奪い返す。
  移設が済むまで両系の併用は禁止する。
- 未解決: HA の `bluetooth` 統合は AppArmor の D-Bus 拒否で `setup_retry` のまま
  （2026-12-10 00:50 から）。本事象とは独立だが併せて復旧が必要。

### 決定の変更（2026-12-11 16:05）

- 再生番組（やる気モード、睡眠プログラム、再再生ガード、07:30 起床時の音楽）の管理は
  **Muse 側に一任**する。PC 側にスケジューラ・timer は置かない。
- PC 側に残すのは「ローカル音源を鳴らせる能力」のみとする。具体的には
  `mpd-local.service`、`~/Music/tones/`、`~/bin/tone-gen.rs`、`tone-play.sh`、
  `echo-bt-watch.sh` を保持し、いずれも常駐スケジュールとしては使わない。
- 既定シンクは PC スピーカー（USB DAC）へ戻し、Echo とは**必要時のみ**接続する。
  Echo は Bluetooth 入力と Amazon Music を同時に鳴らせないため、Muse 運用中に
  BT を接続すると番組の再生を止めてしまう。
- 接続を再開するときは `echo-bt-watch.sh` を使い、Echo 名または MAC
  （`E8:4C:4A:6F:65:86`）を検出させて 既定シンク切替と MPD 再起動まで自動化する。
- 未解決: HA の `bluetooth` 統合は AppArmor の D-Bus 拒否で `setup_retry` のまま。

### 運用

- 再生: `tone-play.sh <gamma|beta|alpha|theta|delta>`、停止: `tone-play.sh stop`
- 音源: `~/Music/tones/`（MPD の `music_directory`）
- 生成: `~/bin/tone-gen.rs`（rust-script、`<gate_hz> <carrier_hz> <seconds> <out.wav> [amp]`）
- 接続: `echo-bt-watch.sh`（Echo 名または MAC を検出して pair → 既定シンク切替 → MPD 再起動）

### 参照

- [Alexa の Bluetooth 接続（ペアリング）方法](https://smart-iot-note.com/alexa-bluetooth/)
