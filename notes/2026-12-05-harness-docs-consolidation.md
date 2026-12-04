---
type: Note
title: "ハーネス設計 15 本の棚卸し統合"
description: "deepseek-harness default-workspace docs のハーネス設計 15 文書を重複・矛盾・採用候補・保留で 1 枚に統合し、Gemini オーケストレーター役割表と Claude / GPT 未決事項、次の 3 タスクを確定する。"
tags:
  - harness
  - orchestration
  - consolidation
generated:
  by: dsh
  at: "2026-12-05T03:05:00+09:00"
status: "draft"
---

## 結論

- 15 本は「保証レベル 5 段 + Core + オーバーレイ + ID 付き統制表」という同一骨格を、
  接頭辞（D / O / E / A / C / H / K / J / S / M / R / F）違いで反復している。
  逐語反復は 13 文書中 11 文書で確認した（P1 / P2 / P10）。
- その一方で、データ分類・承認ゲート・最上位レベル（X4）・成果物スキーマ・再評価クロックは
  文書ごとに独立して再設計されており、共通化と差異化が混在している（P3〜P5、P7、P8）。
- 原文照合まで検証した不整合は 9 件（V2〜V10）。別の棚卸しで「15 本目」と呼ばれていた
  `session-switch-segment-clock-feasibility` は設計ではなく実装証跡であり、設計の棚卸しとは区分を分ける。
- オーケストレーション（Gemini / Claude / GPT）の記述は 15 本のどこにもなく（P6）、
  役割表は仮説段階である。統合の第一候補は「保証レベル 5 段とデータ分類の共通定義を
  1 文書に括り出し、各文書は接頭辞とドメイン例だけ持たせる」ことである。

## 調査の方法と出典の性格

- swarm-research の 6 ラウンド・プロトコル（R1〜R6）を完全無制限プロファイルで実行した。
  R2 は 6 担当（文書グループごと）で計 60 件の抽出、R3 は横断仮説 7 項目の裏付け取り、
  R4 は R2 / R3 と別モデルで採用予定主張 10 件（V1〜V10）の原文照合、R5 はギャップ無しで完了、
  R6 はこの統合 Note。同時起動上限は 80 / 深度は 80 だが、実使用は必要最小限（R2 で 6、R3 で 1、R4 で 2）。
- 子の報告は全て `path:line` 付き原文引用付きの findings で受け取った。
  R3 で 1 件の転記ミス（V1、原文は正字）を検出したため、引用は R4 の原文照合を優先する
  Runtime Proof の原則で扱った。
- 全 findings の情報源はローカル文書の読み取りである。外部一次情報の照合は今回の範囲外で、
  「別文書と重複する」判定は文書間比較であり、規制や教材の正しさの検証ではない。

## 棚卸し対象

`document/deepseek-harness/default-workspace/docs/` の 15 文書。

## 横断パターン（重複の柱）

P1〜P10 は 15 本を横断する重複パターン。棚卸し表はこの番号を参照する。

- P1: 保証レベル 5 段「参照 → 下書き → 承認後実行 → 事後監査 → 自律」の反復。
  逐語反復 11 文書（meta、occ、edu、clinic、hospital、care、job、ses、auto、creator、family）。
  変種 2 文書（enterprise は語彙を独自言い換え、english は「意味」列なし）。
- P2: 「1 つの Core + オーバーレイ + 保証レベル」三層構造の同型定義（12 文書、english は Core 継承の変種）。
- P3: データ分類体系が文書ごとに再設計。分類数 5〜7、語彙は
  「個人 / 患者個人 / 生徒本人・生徒本人相当 / 顧客・エンジニア」とドメイン名詞化も混在。
  education は同一文書内でも Core 表（6 分類）とデータ設計（7 分類）で揺れる。
- P4: 承認ゲート・「人間が握る」対象の独立列挙。5 文書が同一列構造のテーブルを持ちながら、
  列挙内容に参照関係がなく共通リストが無い。
- P5: 成果物を機械可読スキーマで定義するのは meta（HDP）と enterprise（policy as code）のみ。
- P6: オーケストレーター・モデル役割の記述は 15 本にない。近接する記述は
  meta の「赤チームは新しいセッション・別モデルで走らせる」と
  learning-plan の「親が指摘を取捨選択する」「親が Runtime Proof で確認」のみ。
- P7: 「法改正・モデル更新をトリガに版を上げて再承認する」型のハーネス自体の再評価クロックは
  meta（MC12 / G7）にのみ定義があり、マップ系・ドメイン系 12 文書にない。
  月次点検（english、enterprise）や定期人権レビュー（hospital）など運用レベルの定期レビューは存在する。
- P8: 最上位レベル（X4）の運用スタンスが 2 系統に分裂。
  「使わない」派（D4、K4、F4、J4、S4、M4、R4、clinic / hospital）と
  条件付き使用派（A4、E4 は正の例付き、O4 は限定使用）。
- P9: 免責文「設計のチェックリストであり、法的助言ではない」の同型反復と、
  「禁止事項」と「やらないこと」の 2 セクション化（auto、creator で内容が重複）。
- P10: ID 付き Core 統制表（OC / EC / C / CC / HC / FC / EE）の同型反復。
  身元・データ分類・モデル登録・ツール許可・承認ゲート・監査ログ・保持削除・DLP・評価・
  インシデント・アクセシビリティ・人間の監督がほぼ同型で、ID 体系のみ異なる。

## 矛盾・不整合（検証済み）

V 番号は R4 で原文照合した不整合。全て実在確認済み（V1 は誤検知の検証）。

| ID | 内容 | 根拠（path:line） | 判定 |
| --- | --- | --- | --- |
| V2 | enterprise の C02 は「個人」分類を持たない | `enterprise-policy-harness-map-2026-12-04.md:45` | verified |
| V3 | education の E4 は条件付き使用 + 正の例あり | `education-harness-map-2026-12-05.md:69` | verified |
| V4 | enterprise の A4 は条件付き使用 + 正の例あり | `enterprise-policy-harness-map-2026-12-04.md:78` | verified |
| V5 | creator で権利譲渡の自動確定禁止が「禁止事項」と「やらないこと」に二重化 | `creator-harness-2026-12-05.md:147`、`:188` | verified |
| V6 | meta の分離職務（自己採点禁止・赤チームは別モデル） | `meta-harness-design-2026-12-05.md:236` | verified |
| V7 | learning-plan の親役割（指摘の取捨選択・Runtime Proof 確認） | `harness-engineering-learning-plan-2026-12-04.md:136`、`:226` | verified |
| V8 | auto-mechanic の記号不整合: 結論は「O2」、表は「M2」。 | `auto-mechanic-harness-2026-12-05.md:28`、`:68`、`occupational-harness-map-2026-12-05.md:65` | verified |
| V9 | family の F4 は表が「使わない」、原則文が条件付き許容を読ませる | `family-harness-2026-12-05.md:97`、`:99-100` | verified |
| V10 | feasibility の未確認事項節が未更新（分布取得済みなのに「まだ取っていない」） | `session-switch-segment-clock-feasibility-2026-12-05.md:44-53`、`:498-499` | verified |
| V1 | hospital:83 に「デ」の誤字があるという R3 の報告 | `psychiatric-hospital-harness-2026-12-05.md:83` | 誤検知（原文は正字） |

V8 は三重の不整合である。auto-mechanic 文書内の O2 と M2、および occupational の O2
（「実行前に人間が承認」）との接頭辞衝突。接頭辞を共通化する際に一掃すべき。

照合未了の矛盾候補（R3 の報告のみで R4 未検証）として、care の K1「確定しない」欠落と
K4 全面禁止（`care-harness-2026-12-05.md:73`、`:76`）を保留に置く。

## 15 本の棚卸し表

| 文書 | 型 | 重複 | 矛盾・不整合 | 採用候補 | 保留 |
| --- | --- | --- | --- | --- | --- |
| `meta-harness-design` | メタ設計 | P1 P2 P5 P10 | 基準文書。文書内矛盾なし | 分離職務、評価原則、HDP | HDP 検査の実装未着手 |
| `harness-engineering-learning-plan` | 学習計画 | P6 の親記述 | 「8 リポジトリ」同定は文書内で解決済み | maker-checker、fan-out + 人間承認 | P07 / P08 教材コード 404 |
| `session-switch-segment-clock-feasibility` | 実装証跡 | P7 とは別系統 | V10: 未確認事項節の未更新 | 観測点可否表、単一クロック条件 | N≥2 実測、配置規約判断 |
| `occupational-harness-map` | 職域マップ | P1 P2 P3 P4 P10 | O4 は限定使用（P8 の中間） | 共通 Core 正本の第一候補 | 8 職域と個別文書の二重管理 |
| `education-harness-map` | 教育マップ | P1 P3 P4 P10 | V3: E4 使用派。文書内 6 / 7 分類揺れ | 年齢帯オーバーレイ | english 継承の基準 |
| `enterprise-policy-harness-map` | 企業マップ | P1（変種）P2 P4 P10 | V2: 個人分類なし。A4 使用派（V4） | policy as code、証跡の最小単位 | 回帰テストの実装 |
| `psychiatric-clinic-harness` | ドメイン設計 | P1 P9 P10 | 免責・児童オーバーレイが病院版とほぼ同一 | 紹介先分離 | 再評価クロック欠落（P7） |
| `psychiatric-hospital-harness` | ドメイン設計 | P1 P10 | CC / HC が番号並行で強制方法同一 | 行動制限台帳、定期人権レビュー | CC / HC 統合か差分化か |
| `care-harness` | ドメイン設計 | P1 P10 | K1 欠落・K4 全面禁止（照合前） | 4 形態を 1 手順にしない原則 | K4 の取扱い方針 |
| `job-search-harness` | ドメイン設計 | P1 P4 P9 | 面接日程は J2、SES の面談日程は S3 | 利益相反の開示、練習ログ非共有 | Stage Overlays の汎用化 |
| `ses-sales-harness` | ドメイン設計 | P1 P3 P4 P9 | 足切り禁止に空白期間を含む（他は含まず） | 偽装請負危険信号→人への昇格 | 禁止属性リストの統一 |
| `auto-mechanic-harness` | ドメイン設計 | P1 P3 P9 P10 | V8: O2 / M2 不整合 + 接頭辞衝突 | 安全の非委譲 | 記号系の統一 |
| `creator-harness` | ドメイン設計 | P1 P9 P10 | V5: 禁止の二重化 | 権利条件表 | 禁止セクションの統合 |
| `family-harness` | ドメイン設計 | P1 P3 P9 P10 | V9: F4 の表と原則の緊張。F2 家族承認 | 危機対応、4 状態オーバーレイ | F4 方針の決定 |
| `english-individual-cram-harness` | ドメイン設計 | P1（変種）P10 | E4 は条件付き（V3 と同系統） | Core 継承の唯一先例 | 継承基準の明文化 |

## 採用候補（統合先）

1. 保証レベル 5 段の共通定義を 1 文書に括り出す。meta の D0〜D4 を基底にし、
   接頭辞（O / E / A / J / S / C / H / K / M / R / F）は各文書のエイリアスに格下げする。
   逐語反復 11 件を共通定義 1 件 + 接頭辞参照に置き換える。
2. データ分類の共通語彙を「公開 / 内部 / 個人 / 要配慮 / 機密 / 禁止」+ ドメイン特化カテゴリ追記型に統一する。
   enterprise の「個人」欠落（V2）と education の文書内揺れをこの 1 定義で吸収する。
3. 承認ゲート対象を「共通リスト（送信・確定・支払・削除・人事・医療）+ ドメイン追記」の 2 層にする。
4. 成果物スキーマは meta の HDP と enterprise の policy as code を統合した 1 スキーマにする。
   P5 の分断を解消する。
5. X4（自律）は「使わない」を既定とし、A4 / E4 型の条件付き使用は例外として明示する（P8 の解消）。
6. 免責文と禁止事項の共通テンプレート化。「禁止事項」と「やらないこと」はどちらか一方に統合する（V5）。
7. Core 統制表の正本化。共通 Core（C01〜C12 系）を 1 つ定義し、OC / EC / CC / HC / FC / EE は差分だけ持たせる（P10）。
8. 再評価クロックの統一定義。meta の MC12 / G7 型（法改正・モデル更新をトリガに版上げ・再承認）を
   全マップに適用する（P7）。
9. Core 継承の基準を明文化する。english（EC01〜EC14 継承 + EE01〜EE06 追加）が唯一の先例であり、
   「同一ドメイン系統内では継承、別系統ではパターン参照」という基準を meta 側に置く。

## 保留（設計判断待ち）

- `session-switch-segment-clock-feasibility` は設計ではなく実装証跡。棚卸しでは「証跡」区分に置き、
  P7（設計のクロック欠落）と混同しない。
- `harness-engineering-learning-plan` は教材移植計画であり、マップ系・ドメイン系とは別系統。
  TODO 側の「8 リポジトリ」表記の同定は文書内で解決済み。
- 赤チーム運用（meta の分離職務）を 14 本へ適用するかは未決。swarm の R4 型敵対検証と接続できるが、
  コストと枠消費の判断が要る。
- care の K1 / K4（V 番号未付与）は R4 の原文照合が未了。共通定義の草案に含めず保留。
- `keep-alive-pr2-decomposition-2026-12-05.md` の #7 との整合は今回の担当外で未確認。
- R3 ワーカーの引用に転記ミス（V1）があった。子の引用は親側の原文照合で検収する原則を維持する。

## Gemini オーケストレーター役割表

仮説ノート（`2026-12-05-harness-orchestration-hypothesis.md`）の役割表に R2 / R3 の発見を統合した。
P6 のとおり、15 本からオーケストレーションの直接根拠は取れないため、
根拠欄は AGENTS.md §7 と learning-plan の親役割（V7）が中心である。

| 層 | 第一候補 | 代替 | 根拠・状態 |
| --- | --- | --- | --- |
| 計画・割当（オーケストレーター） | Gemini 4 Neon（Task / Antigravity） | Gemini 4 Carbon | 仮説。比較未実施。15 本に根拠なし（P6） |
| 統合・書き込み・最終検証（親） | DSH（web） | opencode Go | learning-plan の親役割（V7）、AGENTS.md §7 |
| 探索・要約ワーカー | `free-explore`（Zen） | `nvidia-fast`（GLM 5.3 Flash） | 実測済み（3.6〜7 秒） |
| 巨大文脈 | `amd-long-context`（1M） | `logfare-fallback`（本文渡し要約のみ） | capacity 19〜90 秒で変動 |
| 赤チーム・敵対検証 | 別担当 × 別モデル（meta の分離職務） | Claude（未定） | 今回の R4 で実証（R2 / R3 と別モデルで原文照合） |
| レビュー | `nvidia-reviewer` | Claude | Claude の役割未決 |
| ローカル実行 | Antigravity CLI（agy 1.5.24） | 親 | 実測済み。枠防衛は 1 週間の /usage 記録中 |
| GPU・ノートブック | Colab の `agy` | - | 199.76 CU（別枠、2026-12-05 実測） |
| 画像 | DeepAI Code（GUI） | - | 無料枠のみ |
| 将来 | GPT | - | 未契約 |

## Claude / GPT の未決事項

- Claude: 候補は 3 系統ある。「別陣営の辛口レビュー」（`nvidia-reviewer` との比較）、「文章の推敲」、
  「Antigravity 同梱 Claude 枠のリリーフ」。どれが Gemini より優れるかは未比較。
  Antigravity 枠を消費するため、1 週間の `/usage` 記録と連動して判断する。
- GPT: 未契約。契約後に比較する場合の軸は、分解精度、待ち時間、コスト、訂正回数。
  「第二オーケストレーター」か「異モデル合議」かも未決。
- 共通: P6 のとおり 15 本に Gemini / Claude / GPT の記述がない。役割表は仮説であり、
  次の比較試験（タスク 3）で判断材料を作る。meta の「赤チームは別モデル」は
  特定モデルを指定しない設計原則として先行している（V6）。

## 次に実行する 3 タスクと検証方法

1. 保証レベル 5 段の共通定義文書を 1 枚作り、15 本を参照に差し替える（P1 の解消）。
   検証: 下記のコマンド集で逐語反復の数を数え、11 件 → 共通定義 1 件 + 接頭辞参照に減ったことを確認する。
   併せて okf-validate と markdownlint を 0 件で通す。
2. V8 / V9 / V10 の不整合を各文書で修正する。auto-mechanic の結論部を O2 → M2 に、
   family の F4 を表と原則で揃え、feasibility の未確認事項節を分布取得済みの実態に更新する。
   検証: 修正行の diff が R4 の根拠行（V8 / V9 / V10 の path:line）と対応すること、
   修正対象 3 文書の markdownlint が 0 件であることを確認する。
3. オーケストレーター比較試験を 3 種類のタスクで実施する（親 / Gemini Task + Neon / Claude）。
   検証: 同一タスクで計画の package 分解数、検証方法の明示、失敗予見の有無を比較表にし、
   `reports/` に記録する。Claude / GPT 未決事項と Antigravity 枠の消費を同じ試験で測る。

### 確認・検証コマンド集（タスク 1 の実行順）

```bash
cd /home/<user>/ドキュメント/作業用/Policy_discussion_casualconversation
# (1) 逐語反復の現状カウント（統合前の基準値。11 文書で 11 件以上を期待）
grep -rn "参照 → 下書き → 承認後実行 → 事後監査 → 自律" \
  /home/<user>/document/deepseek-harness/default-workspace/docs/ | wc -l
# (2) 共通定義作成・差し替え後に再カウント（1 件 + 接頭辞参照に減ったことを確認）
grep -rn "参照 → 下書き → 承認後実行 → 事後監査 → 自律" \
  /home/<user>/document/deepseek-harness/default-workspace/docs/ | wc -l
# (3) リポジトリのゲート検証
markdownlint -c .markdownlint.jsonc --dot notes/ chats/ adr/ reports/ \
  templates/ README.md AGENTS.md index.md log.md
rust-script scripts/okf-validate.rs
rust-script scripts/okf-index.rs --check
```

## 参照

- 対象文書: `document/deepseek-harness/default-workspace/docs/` の
  `*harness*.md` 14 本と `session-switch-segment-clock-feasibility-2026-12-05.md`（計 15 本）。
- 関連: [ハーネス設計の棚卸しとオーケストレーター仮説](2026-12-05-harness-orchestration-hypothesis.md)。
  本 Note が仮説ノートの「次の一手」の 1 項目目を消化した。
- 出典の性格: 全 findings はローカル文書の読み取り（`path:line` 付き）。
  検証済み主張は R4 で原文照合済み。R3 で 1 件の転記ミス（V1）を検出・除外した。
- 記録日: 2026-12-05。子エージェントは `console-nvidia` の GLM-5.3-Flash（R2 / R3）と
  Nemotron 3.5 Lightning（R4）で実行し、Go 枠・従量課金は未使用。
