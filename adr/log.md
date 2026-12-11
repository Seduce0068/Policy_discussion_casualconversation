# ADR 更新履歴

## 2026-12-11

- 15:35 - [ADR-004 Echo のローカル音源再生](ADR-004-echo-local-audio-via-bluetooth-and-mpd.md)
  を追加。Amazon Music 依存をやめ、PC ローカル音源を長尺再生する経路と制御面を確定。
- 16:05 - [ADR-004](ADR-004-echo-local-audio-via-bluetooth-and-mpd.md) に「決定の変更」を追記。
  再生番組の管理は Muse 一任とし、PC 側は再生能力のみ保持、Echo へは必要時のみ接続する。

## 2026-12-04

- 23:20 - [ADR-001](ADR-001-combini-e-receipt.md) に `status: draft` を追加し、
  ADR の状態を明示。

## 2026-11-30

- 04:25 - [ADR-003 ハーネス移行容易化の共通正本・アダプタ構成](ADR-003-harness-migration-ease.md)
  を追加。7 ハーネスの設定移行を共通正本・3 分離・既存ツール委譲で実現する設計決定を記録。

## 2026-10-28

- 18:30 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  パフォーマンスは優先度の高い要件としない方針を追記。
- 18:22 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  DB を Oracle 26AI Free、ビルドを Gradle、画面を Thymeleaf、バッチを Spring Batch に変更。

## 2026-10-27

- 19:43 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  JDK を Azul Zulu 25（無償版）に確定し、標準 API に限定する方針を追記。
- 19:38 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  移行の内製主体と外部支援の範囲を追記。
- 19:33 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  有償サポートの位置づけを追記。
- 19:26 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  JDK ディストリビューションの選定を追加。
- 19:20 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を更新。
  Java 25 LTS を採用する方針に修正。
- 18:52 - [ADR-002 Spring Boot + Doma 3 への移行と Excel 設計書の Markdown 化](ADR-002-spring-boot-doma3-excel-to-markdown.md) を追加。
  Spring Boot 4.x、Doma 3、Markdown を SSOT とする決定と移行計画を記録。

## 2026-10-21

- 18:08 - ディレクトリ別の更新履歴を開始。

## 2026-10-19

- 21:00 - [ADR-001 コンビニ電子レシート](ADR-001-combini-e-receipt.md) を追加。
