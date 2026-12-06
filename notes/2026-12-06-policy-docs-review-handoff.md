---
type: Note
title: "DSH 引き継ぎ: Policy 7 文書レビュー指摘の修正と一次確認"
description: "ADR-001・教育系 3 文書・会計系 2 文書・放送ニュースガバナンスの計 7 文書レビュー指摘をローカル DSH で修正・一次確認する実行プロンプト"
tags:
  - dsh-handoff
  - review
  - okf
  - documentation
generated:
  by: "gemini"
  at: "2026-12-06T18:59:00+09:00"
status: "draft"
---

## 目的

2026-12-06 に実施した本リポジトリ内 7 文書の横断レビューで検出した誤字・事実誤認・計算矛盾・
仕様内不整合・相互リンク欠如を、ローカル DSH で順次修正し、一次資料の未確認項目を解消する。

## 対象 7 文書

- `adr/ADR-001-combini-e-receipt.md`
- `chats/2026-10-20-studysapuri-sale-and-video-learning.md`
- `notes/2026-10-20-open-stack-ai-tutor.md`
- `reports/2026-11-09-public-nonprofit-accounting-v2-v3-diff.md`
- `reports/2026-11-09-public-nonprofit-accounting-standard-v3-wd03.md`
- `reports/2026-11-09-education-dx-open-textbook-ai-tutor.md`
- `reports/2026-11-09-broadcast-news-transparency-governance.md`

## 実行ルール

- 変更はブランチを切って PR で提出し、CI（`docs.yml` / `secret-scan.yml`）通過後にマージする。
- 事実と推測を混ぜない。一次資料が確認できない項目は推測で埋めず、確認待ちとして明記する。
- 各文書の行長は 120 文字以内（コードブロック・表を除く）、最初の見出しは `##` とする。
- 秘密情報やローカル絶対パスをコミットしない。

## タスク一覧（優先順）

### Task 1: `adr/ADR-001-combini-e-receipt.md` の文字化け・誤記・KPI 修正（最優先）

1. frontmatter の自己検証 `verified:` ブロック（L13–15）を削除し、他 6 文書と揃える。
2. 多言語混入・誤字 9 か所を修正する。
   - L38 `数据` → `データ`
   - L109 `本部側าก動機` → `本部側の動機`
   - L128 `opt-in の宥めすかし (負担)` → `opt-in の負担 (操作障壁)`
   - L131 `びり統合` → `統合`
   - L136 `対応梯度` → `対応度合い`
   - L149–150 `前近例` → `前例`
   - L176 `データ資産化意愿` → `データ資産化意向`
   - L232 `同時实现` → `同時実装`
   - L259 `電子パスが IIR を向上させた段階で selon 段階的に` →
     `電子レシートの利用率が十分に向上した段階で段階的に`
3. L112・L199・L220・L261 の `JDLA 標準フォーマット` / `JDLA スキーマ` を
   `経産省標準電子レシートフォーマット` / `経産省標準スキーマ` へ修正する
   （JDLA は日本ディープラーニング協会であり、2018 年実証は経産省・NEDO の標準電子レシート仕様）。
4. L247–251 の KPI（局所上限 60% と紙廃止禁止ライン 95%）について、60% を第 1 段階、
   95% 到達施策（現金・非連携決済含む）を別 ADR で扱う旨を明記して矛盾を解消する。
5. ローカル・一次確認を実施する。
   - L229 `reports/e-receipt-feasibility-report.md` は実ファイル名
     `reports/2026-10-19-e-receipt-feasibility-report.md` へ修正し、§7.2 の該当箇所を確認する。
   - L236 `セブン: 低 (7iD 決済ベース)` の記載が現行のセブンアプリ決済仕様と合うか一次確認する。

### Task 2: `notes/2026-10-20-open-stack-ai-tutor.md` の計算修正と重複統合

1. L202–203 の 5 時間枠計算を修正する。毎時 0.84 ドル消費の場合、5 時間消費は 4.20 ドルで
   5 時間枠（12 ドル）には達せず、先に効くのは週枠（30 ドル、約 35.7 時間）である。
   5 時間枠が先に効くのは毎時 2.40 ドル超の場合と明記する。
2. `## 学習利用の実害は立証されているか`（L144–165）と `## データ学習の実際`（L166–188）の
   重複記述（個人利用とサービス提供の線引き・保持期間・データ最小化）を統合する。
3. L205–211 の個別モデル名・zero-retention / trial 条件に確認日と一次参照 URL を補完する。
4. `## 参照` に `../chats/2026-10-20-studysapuri-sale-and-video-learning.md` と
   `../reports/2026-11-09-education-dx-open-textbook-ai-tutor.md` の相対リンクを追加する。

### Task 3: 会計系 2 文書の不整合解消とリンク補完

1. `reports/2026-11-09-public-nonprofit-accounting-standard-v3-wd03.md`:
   - L21 `同梱 spec/` を `同梱 registries/・requirements/・schemas/` へ修正する。
   - L232 の ID 例 `CONF-B05-001` を §23 実データ形式に合わせて `CONF-B-05-002` へ修正する。
   - §7.4（L269）に、§23 の複合義務（`CONF-B-03-004`、`CONF-B-07-003`、`CONF-B-12-005` 等）は
     Candidate Specification 移行時に分割または許容規則を明文化する旨を追記する。
   - `## 参照` に `2026-11-09-public-nonprofit-accounting-v2-v3-diff.md` の相対リンクを追加する。
2. `reports/2026-11-09-public-nonprofit-accounting-v2-v3-diff.md`:
   - L111 の「教育DXレポート」に `2026-11-09-education-dx-open-textbook-ai-tutor.md` への
     相対リンクを張る。
   - L113 のタイムスタンプ再整理に v3 の `OI-01` / `OI-03` との対応を追記する。

### Task 4: 教育系 2 文書の規約統一・一次出典確認・相互リンク

1. `reports/2026-11-09-education-dx-open-textbook-ai-tutor.md`:
   - 本文中 15 か所のセクション区切り `---` を削除し、他 6 文書と規約を統一する。
   - §2.4（L109）のデジタル庁 2026-03-31 報告の一次 URL を検索して追記する。
   - `## 参照` に `../notes/2026-10-20-open-stack-ai-tutor.md` と
     `../chats/2026-10-20-studysapuri-sale-and-video-learning.md` への相対リンクを追加する。
2. `chats/2026-10-20-studysapuri-sale-and-video-learning.md`:
   - L56–57 の売却理由の断定を推測表現へ改める。
   - L90–92 の AI 家庭教師料金の二次出典を OpenAI / Google 公式一次 URL へ差し替える。
   - L97–98 のフォローアップ（買い手・契約条件の続報有無）を確認し、更新または保留理由を記載する。
   - 関連ノート・関連レポートへの相対リンクを追加する。

### Task 5: `reports/2026-11-09-broadcast-news-transparency-governance.md` の工程順見直し

1. §19 の工程順を修正し、実ニュース原稿 1〜2 本での 5 分類試行アノテーションと
   `Active PoC Spec`・`Study Protocol`・`Reference Standard Protocol`・`SAP` の初期ドラフト作成を、
   3 モデル Cross-review（Pass A / Pass B）の前に配置する。
2. §20（未解決事項）に放送法（第 4 条等）・BPO・編集権および表現の自由との整理
   （PoC 段階での非対象範囲の明記を含む）を追加する。

## 検証コマンド

```bash
git status -sb
git diff --stat
# リポジトリ内バリデータ・markdownlint が利用可能なら実行
markdownlint adr/ADR-001-combini-e-receipt.md chats/2026-10-20-studysapuri-sale-and-video-learning.md notes/2026-10-20-open-stack-ai-tutor.md reports/2026-11-09-*.md
```

## 完了条件

- Task 1〜5 の修正を反映した PR が作成され、`docs.yml` と `secret-scan.yml` が通過していること。
- 一次資料の確認結果（確認済み URL または未公表の事実）が該当文書または PR 本文に記録されていること。
