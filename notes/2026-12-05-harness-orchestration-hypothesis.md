---
type: Note
title: "ハーネス設計の棚卸しとオーケストレーター仮説"
description: "ドメイン別ハーネス設計 15 本を後で棚卸しするための索引と、Gemini をオーケストレーターにする作業仮説、Claude と GPT の未決事項を整理する。"
tags:
  - harness
  - orchestration
  - gemini
  - claude
  - todo
generated:
  by: opencode
  at: "2026-12-05T01:24:00+09:00"
status: "draft"
---

## 作業仮説

現時点の仮説。出典は未確認で、比較試験も未実施。

- **オーケストレーターは Gemini 系**（Task + Gemini 4 Neon、または Antigravity Neon）。
  タスク分解、依存の整理、最適化、長い文脈の保持に向くと言われている。
- **Claude の役割は未定**。候補は「別陣営の辛口レビュー」「文章の推敲」
  「Antigravity 同梱 Claude 枠のリリーフ」。どれが Gemini より優れるかは未検証。
- **GPT は未契約**。契約後に「第二オーケストレーター」「異モデル合議」を比較する。
- 親（OpenCode Go）は、実行・統合・書き込み・最終検証に残す。
  オーケストレーターは「計画と割り当て」に限定する。

## 役割表

| 層 | 第一候補 | 代替 | 状態 |
| --- | --- | --- | --- |
| オーケストレーター | Gemini 4 Neon（Task / Antigravity） | Gemini 4 Carbon | 仮説。比較未実施 |
| 探索・要約ワーカー | `free-explore`（Zen） | `nvidia-fast` | 実測済み（5〜7 秒） |
| 第二意見 | `nvidia-fast`（GLM 5.3 Flash） | `amd-long-context` | 実測済み（3.6 秒） |
| 巨大文脈 | `amd-long-context`（1M） | `logfare-fallback` | capacity 変動あり |
| ローカル実行 | Antigravity CLI | 親 | 実測済み |
| GPU・ノートブック | Colab の `agy` | - | 実測済み |
| レビュー | `nvidia-reviewer` | Claude | Claude の役割未定 |
| 画像 | DeepAI Code（GUI） | - | 無料枠のみ |
| 将来 | GPT | - | 未契約 |

## オーケストレーターの渡し方

`gemini-proxy.py` に `orchestrator` profile を追加した。

```bash
gemini-proxy.py relay --surface task --profile orchestrator \
  "このリポジトリのリファクタを計画して"
```

Task + Gemini 4 Neon で、次の形式の計画を出させる。

- 独立した作業 package に分ける。
- 各 package に worker（free-explore / nvidia-fast / amd-long-context /
  Antigravity / Colab / 人間）、入力、期待する出力、検証方法を付ける。
- 最小限の順序にする。生産コードは書かない。
- 前提と「最初に失敗しそうな検査」を明示する。

## 棚卸し対象

`document/deepseek-harness/default-workspace/docs/` の 15 本。

| 文書 | 内容 |
| --- | --- |
| `meta-harness-design-2026-12-05.md` | 設計プロセス、成果物スキーマ、分離職務、評価 |
| `occupational-harness-map-2026-12-05.md` | 職域別ハーネスの全体マップ |
| `job-search-harness-2026-12-05.md` | 就活・転職 |
| `auto-mechanic-harness-2026-12-05.md` | 自動車整備 |
| `care-harness-2026-12-05.md` | 介護・障害者支援 |
| `creator-harness-2026-12-05.md` | クリエイター |
| `family-harness-2026-12-05.md` | 家族 |
| `ses-sales-harness-2026-12-05.md` | SES 営業 |
| `education-harness-map-2026-12-05.md` | 教育の全体マップ |
| `english-individual-cram-harness-2026-12-05.md` | 英語個人塾 |
| `psychiatric-clinic-harness-2026-12-05.md` | 精神科クリニック |
| `psychiatric-hospital-harness-2026-12-05.md` | 精神科病院 |
| `enterprise-policy-harness-map-2026-12-04.md` | 企業ポリシー |
| `harness-engineering-learning-plan-2026-12-04.md` | 学習計画（8 リポジトリ） |
| `session-switch-segment-clock-feasibility-2026-12-05.md` | 性能計測。設計ではなく実装の証跡 |

## 未解決

- Gemini が本当にオーケストレーターに最適か。同じタスクを親・Gemini・Claude で比較する。
- Gemini の Task と Antigravity で、同じ計画を出せるか。handoff の劣化を測る。
- Claude の固有価値。レビュー、推敲、実装のどれに向くか。
- GPT を足したときの改善幅。第二オーケストレーターか、異モデル合議か。
- 失敗時のフォールバック。Gemini が落ちたら親が続けるのか、Claude に渡すのか。

## 次の一手

- [ ] 15 本を読み、重複・矛盾・採用候補を 1 枚に統合する
- [ ] `orchestrator` profile を 3 種類のタスクで試し、計画の質を比較する
- [ ] Claude の役割を A/B する（レビュー、推敲、実装）
- [ ] GPT 契約時の比較軸を決める（分解精度、待ち時間、コスト、訂正回数）
- [ ] オーケストレーターの出力を `HANDOFF.md` の形式に固定する
