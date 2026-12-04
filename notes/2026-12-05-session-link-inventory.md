---
type: Note
title: "セッション由来の X リンクと文書の棚卸し台帳"
description: "2026-12-02〜05 のセッションで参照した X 投稿・外部文書・作成物を、後から棚卸しできる形で保管する。"
tags:
  - archive
  - x-links
  - research
  - todo
  - session
generated:
  by: opencode
  at: "2026-12-05T00:37:24+09:00"
status: "draft"
---

## 目的と保存場所

- 会話中に登場した X 投稿と外部文書を、後からまとめて棚卸しできるようにする。
- 正本はローカルの機械可読アーカイブ。本文は複製せず、URL と短い文脈だけを残す。
- ローカル正本: `~/.local/share/session-archive/2026-12-05/`
  - `x-links.tsv`: X の投稿・記事 103 件（重複除去、ユーザー投入は 90 件）
  - `documents.tsv`: X 以外の参照 URL 410 件
  - `x-links-curated.md`: 上記をテーマ別に並べた読み物版
  - `summary.json`: 件数と生成時刻
- 再生成: `~/.config/opencode/scripts/session-links-export.py`
  - OpenCode のセッション DB を読み取り専用で開き、ツール入力とユーザー発話だけを見る。
  - ツール出力の本文は含めない（ページ内のナビゲーション URL を拾わないため）。

## 主要な X リンク

### Antigravity / Gemini 4 Neon / Colab

- [@0xMovez の Gemini 4 Neon エージェント構築 8 ステップ](https://x.com/0xMovez/status/2125577359269019791)
  - 記事形式。モデル選択からチーム構成までのチュートリアル。
- [@AnnatarXBT の harness engineering codelab](https://x.com/AnnatarXBT/status/2128032922317766871)
  - 「エージェントはモデル＋ハーネス」という説明の一次候補。
- [@lucky_note_lab の 4 層ハーネス設計](https://x.com/lucky_note_lab/status/2128074804272238849)
  - Google 直伝として紹介された構成。`29meat_ai` の実践版もある。
- [@29meat_ai の 4 層ハーネス実践](https://x.com/29meat_ai/status/2128411546204402156)
- [@kodama_aiojisan の /swarm 教科書](https://x.com/kodama_aiojisan/status/2128617024800932274)
- [@N01ennn の Google エンジニアのエージェント構築](https://x.com/N01ennn/status/2128510134141792762)
- [@kimuai08 の Antigravity × Gemini 神機能 12 選](https://x.com/kimuai08/status/2128489260777189551)
- [@daifukujinji の「思いどおりに直す 7 つの技」](https://x.com/daifukujinji/status/2128776339528597977)
- [@ery_treasure の Colab × Antigravity 活用術](https://x.com/ery_treasure/status/2128612492092019124)
  - 無料 Colab と `agy` の組み合わせ。今回の Colab 検証と直結する。
- [@29meat_ai の Antigravity 5 時間枠の教科書](https://x.com/29meat_ai/status/2128851836249534940)
  - 週次上限、3 つの別バケツ、Drive 中継、`.antigravityignore`。
  - 4 倍・30〜50% は未検証。`.antigravityignore` と `useG1Credits` はローカルで確認。
- [@r__morita の deep-research スキル](https://x.com/r__morita/status/2128656022558646418)
  - Apache 2.0 で改変・再配布可。

### Muse

- [@Maruo_AI の Muse AI 社員 7 選](https://x.com/Maruo_AI/status/2128430843056255468)
  - プロンプト付き。役割分担の参考。
- [@lwssfxhj の muse-tan AGENTS.md 解説](https://x.com/lwssfxhj/status/2128675657660190880)
  - `muse-tan` の価値は X 読み取りよりルール群、という指摘。
- [@Akki_AI7 の Muse × Antigravity スマホ完結](https://x.com/Akki_AI7/status/2128099256791925063)
- [@29meat_ai の Muse の頭脳を Gemini 4 Neon にする教科書](https://x.com/29meat_ai/status/2128492736340980121)
- [@ryo_grid の Muse で deepwiki 風を作るツール](https://x.com/ryo_grid/status/2128715468613857296)
- [@kalipusitkk の Top-MuseAi-Projects 237 件](https://x.com/kalipusitkk/status/2128768773981131181)
- [@Makoto_Katagiri の Muse 1 週間運用 note](https://x.com/Makoto_Katagiri/status/2128507724682133636)

### 記憶・ナレッジ

- [@N_Taisho の「AI エージェントの記憶は生ログ検索が強い」](https://x.com/N_Taisho/status/2128615761447207143)
  - `hatchery.build` の The bitter lesson for agent memory の紹介。
- [@v1lrok の Obsidian CEO の vault テンプレート](https://x.com/v1lrok/status/2128507637159371208)
- [@Mr_Buzzoni の Karpathy-style knowledge stack](https://x.com/Mr_Buzzoni/status/2066904909849440434)
- [@Mr_Buzzoni の Obsidian + Gemini 4 Neon + Jev の second brain](https://x.com/Mr_Buzzoni/status/2128755342121087024)

### ハーネス / Skills / エージェント設計

- [@suna_gaku の Skills over MCP 実践](https://x.com/suna_gaku/status/2128779859375915127)
  - `AGENTS.md` を約 1/3 にした記事の紹介。
- [@chenchengpro の AGENTS.md / SKILL 監査](https://x.com/chenchengpro/status/2128701769312305296)
- [@savvy_luvvvv の harness engineering 8 リポジトリ学習コース](https://x.com/savvy_luvvvv/status/2128518623056499095)
- [@Stanleysobest の harness engineering 解説](https://x.com/Stanleysobest/status/2128462433706799284)
- [@hanakoxbt の Loops and Graphs](https://x.com/hanakoxbt/status/2091515787366306154)
  - エージェントのループとグラフ、最後だけ承認する設計。

### 品質・コードレビュー・法規

- [@Shumpei の SQiP 2026 論文 2 冠](https://x.com/Shumpei/status/2128074226204811750)
  - レビュー観点とテスト判断を AI に教える取り組み。
- [@koder_dev の全法令 git 化](https://x.com/koder_dev/status/2120094615017799959)
- [@cu30rry_ の「良いコードはプロンプトよりコードベース」](https://x.com/cu30rry_/status/2128762982889070738)

## 参照した文書

### 規約・料金・公式

- [Gemini API Additional Terms](https://ai.google.dev/gemini-api/terms)
- [Google Antigravity Additional Terms](https://antigravity.google/terms)
- [Antigravity Pricing](https://antigravity.google/pricing)
- [Antigravity CLI reference](https://antigravity.google/docs/cli/reference)
- [Google Terms of Service](https://policies.google.com/terms)
- [Gemini Apps Privacy Hub](https://support.google.com/gemini/answer/13594961)
- [Colab FAQ（無料枠の制限）](https://research.google.com/colaboratory/faq.html)
- [Colab の Antigravity CLI 発表（Medium）](https://medium.com/google-colab/antigravity-cli-now-works-in-google-colab-f72fc4d45d52)
- [Colab の Antigravity CLI サンプルノートブック](https://colab.research.google.com/notebooks/antigravity_cli.ipynb)
- [Gemini API pricing](https://ai.google.dev/gemini-api/docs/pricing)
- [Gemini API rate limits](https://ai.google.dev/gemini-api/docs/rate-limits)

### 記事・調査

- [The bitter lesson for agent memory](https://hatchery.build/blog/the-bitter-lesson-for-agent-memory)
- [Skills over MCP で作業手順をスキル化した話](https://zenn.dev/marvelousu/articles/skills-over-mcp-practice)
- [AI エージェント時代の E2E 自動テスト](https://zenn.dev/tsuemura/articles/81194bee65de6a)
- [GraphRAG を最小限のコードで作る](https://zenn.dev/salesanalytics/articles/13bfe29b6686b1)
- [SQiP 2026 で論文の賞を 2 つ受賞（Tabelog）](https://tech-blog.tabelog.com/entry/sqip-2026-tabelog-qa)
- [Antigravity で科学データのキュレーション（DeepMind）](https://deepmind.google/blog/scientific-data-curation-citation-verification-with-google-antigravity/)
- [karpathy/autoresearch](https://github.com/karpathy/autoresearch)
- [MiniMax M4 Technical Report（PDF）](https://raw.githubusercontent.com/MiniMax-AI/MiniMax-M4/main/docs/MiniMax_M4_Technical_Report.pdf)
- [Microsoft ai-agents-for-beginners](https://github.com/microsoft/ai-agents-for-beginners)
- [Kaggle: Agents whitepaper](https://www.kaggle.com/whitepaper-agents)
- [Google Cloud: agentic AI の設計パターン](https://docs.cloud.google.com/architecture/choose-design-pattern-agentic-ai-system)
- [Gemini Notebook の MCP](https://developers.google.com/notebook/docs/mcp)
- [Google Colab CLI の発表](https://developers.googleblog.com/introducing-the-google-colab-cli/)
- [Colab で Antigravity CLI を試した記事（Classmethod）](https://dev.classmethod.jp/articles/colab-support-antigravity-cli/)
- [Antigravity で deep-research スキルを試す](https://www.yoshidumi.co.jp/collaboration-lab/google-antigravity-deep-research-skill)
- [Muse 1 週間運用の note](https://note.com/p_katagiri_m/n/n9a4cdcfdf464)
- [認知負荷の減らし方（Speaker Deck）](https://speakerdeck.com/minorun365/2026-11-lab-datsubotorunekku-ningen)
- [デジタル庁ダッシュボードデザイン実践ガイドブック（PDF）](https://www.digital.go.jp/assets/contents/node/basic_page/field_ref_resources/1948e3cd-736a-4378-9e31-039b08d11106/2a3a0ebc/20260331_resources_dashboard-guidebook_guidebook_02.pdf)
- [文化庁 国語施策の報告（PDF）](https://www.bunka.go.jp/seisaku/bunkashingikai/kokugo/hokoku/pdf/93651301_01.pdf)

### リポジトリ・ツール

- [nyanshiba/muse-tan](https://github.com/nyanshiba/muse-tan)
- [ffroliva/gflow](https://github.com/ffroliva/gflow)
- [robbietilton/Editroom](https://github.com/robbietilton/Editroom)
- [Aenvo/MuseLink](https://github.com/Aenvo/MuseLink)
- [aicodedecode/awesome-muse-skills](https://github.com/aicodedecode/awesome-muse-skills)
- [MuseAiBot/Top-MuseAi-Projects](https://github.com/MuseAiBot/Top-MuseAi-Projects)
- [muse-tan x_thread CONNECTOR](https://raw.githubusercontent.com/nyanshiba/muse-tan/main/workspace/custom-connectors/custom.x_thread/CONNECTOR.md)

## このセッションで作った文書

- `notes/2026-12-05-gemini-quota-boundaries.md`（Gemini 4 経路のクォータと規約）
- `.github/workflows/docs.yml`（markdownlint / OKF / 索引の CI）
- `scripts/okf-validate.rs`（OKF frontmatter 検証）
- `docs/session-switch-segment-clock-feasibility-2026-12-05.md`（4 区間プローブ）
- `docs/keep-alive-pr2-decomposition-2026-12-05.md`（keep-alive PR2 分解）
- `docs/lint-ci-gate-audit-2026-12-05.md`（31 リポジトリの lint/CI 監査）
- `docs/jev-scoring-poc-2026-12-05.md`（Jev 採点 PoC）
- `passkey-gateway/docs/mcp-relay.md`（memory-gw OAuth 再実測を追記）
- `~/.agents/references/providers.md`（DeepAI / Colab / Jev を更新）
- `~/.agents/references/agent-memory.md`（raw log + 検索の設計）
- `~/.config/opencode/todo.md`（完了・未着手の更新）
- `~/.config/opencode/scripts/jev-score.py`
- `~/.config/opencode/scripts/deepai-relay.py`
- `~/.config/opencode/scripts/repo-gate-audit.sh`
- `~/.config/opencode/scripts/session-links-export.py`

## 全 X リンク（ユーザー投入 90 件）

```text
2026-12-04 14:49 @0xMovez https://x.com/0xMovez/status/2125577359269019791
2026-12-04 15:01 @m4lkxx https://x.com/m4lkxx/status/2128489667729199190
2026-12-04 15:02 @v1lrok https://x.com/v1lrok/status/2128507637159371208
2026-12-04 15:03 @sora_biz https://x.com/sora_biz/status/2128635696399450508
2026-12-04 15:11 @0xCodila https://x.com/0xCodila/status/2128583831670383051
2026-12-04 15:14 @AventusXcom https://x.com/AventusXcom/status/2128491722716164473
2026-12-04 15:16 @Holy_fox_LLM https://x.com/Holy_fox_LLM/status/2128034825550569674
2026-12-04 15:17 @AM09_21 https://x.com/AM09_21/status/2128524985849520465
2026-12-04 15:18 @firecrawl https://x.com/firecrawl/status/2128537034008461805
2026-12-04 15:19 @MakeAI_CEO https://x.com/MakeAI_CEO/status/2128453946272526761
2026-12-04 15:21 @poteto https://x.com/poteto/status/2126754224843473374
2026-12-04 15:25 @AnnatarXBT https://x.com/AnnatarXBT/status/2128032922317766871
2026-12-04 15:32 @res1dualedge https://x.com/res1dualedge/status/2128488909155844323
2026-12-04 15:33 @undefinedKi https://x.com/undefinedKi/status/2128505981051048441
2026-12-04 15:33 @N01ennn https://x.com/N01ennn/status/2128510134141792762
2026-12-04 15:35 @cu30rry_ https://x.com/cu30rry_/status/2128433059233968485
2026-12-04 15:36 @Mr_Buzzoni https://x.com/Mr_Buzzoni/status/2128439601790595581
2026-12-04 15:37 @0xCodez https://x.com/0xCodez/status/2128540868579840330
2026-12-04 15:41 @hanakoxbt https://x.com/hanakoxbt/status/2091515787366306154
2026-12-04 15:42 @29meat_ai https://x.com/29meat_ai/status/2128411546204402156
2026-12-04 15:44 @integrated1453 https://x.com/integrated1453/status/2128691126546919710
2026-12-04 15:45 @MakeAI_CEO https://x.com/MakeAI_CEO/status/2128484900345188685
2026-12-04 15:49 @DivyanshT91162 https://x.com/DivyanshT91162/status/2128461801100829147
2026-12-04 15:50 @AI_hukugyourabo https://x.com/AI_hukugyourabo/status/2128685734072861126
2026-12-04 15:52 @lwssfxhj https://x.com/lwssfxhj/status/2128675657660190880
2026-12-04 15:53 @lwssfxhj https://x.com/lwssfxhj/status/2128721362047107416
2026-12-04 15:54 @daifukujinji https://x.com/daifukujinji/status/2128439706220437869
2026-12-04 15:54 @harisuke_ai https://x.com/harisuke_ai/status/2128607984381219322
2026-12-04 15:55 @Akki_AI7 https://x.com/Akki_AI7/status/2128611485144293666
2026-12-04 15:56 @savvy_luvvvv https://x.com/savvy_luvvvv/status/2128518623056499095
2026-12-04 15:57 @Jonnyhlkw https://x.com/Jonnyhlkw/status/2128663077822636206
2026-12-04 15:59 @tetumemo https://x.com/tetumemo/status/2128634714428977333
2026-12-04 16:01 @ery_treasure https://x.com/ery_treasure/status/2128612492092019124
2026-12-04 16:02 @dopamine_crypto https://x.com/dopamine_crypto/status/2128504537036288097
2026-12-04 16:03 @niramayo2096 https://x.com/niramayo2096/status/2128654014648590806
2026-12-04 16:03 @twerpzz https://x.com/twerpzz/status/2128679160059166876
2026-12-04 16:05 @asahi_ai_x https://x.com/asahi_ai_x/status/2128604967695241349
2026-12-04 16:05 @lucky_note_lab https://x.com/lucky_note_lab/status/2128735185479078258
2026-12-04 16:06 @ai_ai_ailover https://x.com/ai_ai_ailover/status/2128499999935729764
2026-12-04 16:07 @fukku_ai_BD https://x.com/fukku_ai_BD/status/2128625337823281348
2026-12-04 16:07 @ryo_grid https://x.com/ryo_grid/status/2128715468613857296
2026-12-04 16:09 @fukku_ai_BD https://x.com/fukku_ai_BD/status/2128262950485909923
2026-12-04 16:09 @kimuai08 https://x.com/kimuai08/status/2128489260777189551
2026-12-04 16:10 @realmpyw https://x.com/realmpyw/status/2128444752479875396
2026-12-04 16:11 @Maruo_AI https://x.com/Maruo_AI/status/2128430843056255468
2026-12-04 16:12 @dansyu_callenge https://x.com/dansyu_callenge/status/2128391542935282082
2026-12-04 16:13 @ai_jitan https://x.com/ai_jitan/status/2128474337040581057
2026-12-04 16:14 @rchen1386 https://x.com/rchen1386/status/2128390002681995566
2026-12-04 16:15 @nana39051ma https://x.com/nana39051ma/status/2128090554051473538
2026-12-04 16:22 @Sokichi_Hoshino https://x.com/Sokichi_Hoshino/status/2128276024043667947
2026-12-04 16:23 @asahi_ai_x https://x.com/asahi_ai_x/status/2128692569194500223
2026-12-04 16:26 @hayatasuuu https://x.com/hayatasuuu/status/2128610630189953069
2026-12-04 16:28 @blackright0 https://x.com/blackright0/status/2128154455346708625
2026-12-04 16:30 @ai_ai_ailover https://x.com/ai_ai_ailover/status/2128436894300316056
2026-12-04 16:31 @shingo_copilot https://x.com/shingo_copilot/status/2128658633890398433
2026-12-04 16:34 @Makoto_Katagiri https://x.com/Makoto_Katagiri/status/2128507724682133636
2026-12-04 16:39 @taishiyade https://x.com/taishiyade/status/2128722674969162083
2026-12-04 16:41 @ai_ai_ailover https://x.com/ai_ai_ailover/status/2128085523701157992
2026-12-04 16:41 @blackright0 https://x.com/blackright0/status/2128125806081962326
2026-12-04 16:47 @F8Q75WZwaibw https://x.com/F8Q75WZwaibw/status/2128716442896073025
2026-12-04 16:51 @F8Q75WZwaibw https://x.com/F8Q75WZwaibw/status/2128451766769643930
2026-12-04 16:53 @Stanleysobest https://x.com/Stanleysobest/status/2128462433706799284
2026-12-04 16:54 @taku_ai_case https://x.com/taku_ai_case/status/2128622197120160107
2026-12-04 16:55 @yuyanz_ https://x.com/yuyanz_/status/2128140289227534834
2026-12-04 16:56 @yuyanz_ https://x.com/yuyanz_/status/2128150826711765284
2026-12-04 16:57 @hanimaru_draix https://x.com/hanimaru_draix/status/2128731112038175106
2026-12-04 16:58 @r__morita https://x.com/r__morita/status/2128656022558646418
2026-12-04 16:59 @Stanleysobest https://x.com/Stanleysobest/status/2128502730780201299
2026-12-04 17:00 @haruki_copilot https://x.com/haruki_copilot/status/2128603183325024414
2026-12-04 17:18 @kinopee_ai https://x.com/kinopee_ai/status/2128448839489339730
2026-12-04 17:28 @yohhatu https://x.com/yohhatu/status/2128629123450814859
2026-12-04 17:30 @sora_biz https://x.com/sora_biz/status/2128448002880917857
2026-12-04 17:32 @chenchengpro https://x.com/chenchengpro/status/2128701769312305296
2026-12-04 17:33 @Seria_GovCloud https://x.com/Seria_GovCloud/status/2128288280341025069
2026-12-04 17:34 @Bitaltkun2022 https://x.com/Bitaltkun2022/status/2128745834057715917
2026-12-04 17:35 @ai_ai_ailover https://x.com/ai_ai_ailover/status/2128379960117400057
2026-12-04 17:37 @SalesAnalyticsJ https://x.com/SalesAnalyticsJ/status/2128746876811751834
2026-12-04 18:33 @cu30rry_ https://x.com/cu30rry_/status/2128762982889070738
2026-12-04 18:43 @spyced https://x.com/spyced/status/2128678858484256942
2026-12-04 18:44 @koder_dev https://x.com/koder_dev/status/2120094615017799959
2026-12-04 18:48 @cu30rry_ https://x.com/cu30rry_/status/2128461999642476678
2026-12-04 18:49 @Shumpei https://x.com/Shumpei/status/2128074226204811750
2026-12-04 18:51 @N_Taisho https://x.com/N_Taisho/status/2128615761447207143
2026-12-04 18:55 @beku_AI https://x.com/beku_AI/status/2128773552266744096
2026-12-04 18:57 @kalipusitkk https://x.com/kalipusitkk/status/2128768773981131181
2026-12-04 19:00 @daifukujinji https://x.com/daifukujinji/status/2128776339528597977
2026-12-04 19:10 @suna_gaku https://x.com/suna_gaku/status/2128779859375915127
2026-12-04 22:38 @Mr_Buzzoni https://x.com/Mr_Buzzoni/status/2066904909849440434
2026-12-04 22:49 @Mr_Buzzoni https://x.com/Mr_Buzzoni/status/2128755342121087024
2026-12-04 22:50 @KinGao476942 https://x.com/KinGao476942/status/2128745495204151681
```

## 棚卸し TODO

- [ ] Antigravity / Neon の記事を 3 本に絞り、4 層ハーネスと `/swarm` を手元で試す
- [ ] Muse の記事を読み、`muse-tan` の AGENTS.md と自分の運用台帳を比較する
- [ ] Gemini Notebook MCP の設定を、`ai_jitan` と `hanimaru_draix` の手順で一度通す
- [ ] 「生ログ検索」と Obsidian vault の併用方法を、`agent-memory.md` に追記する
- [ ] harness engineering の教材リンクを学習計画へ反映する
- [ ] 法令・教育・決済のリンクを、対応する Policy ノートへ接続する
- [ ] Colab / `agy` のリンクを、実機検証 TODO の手順へ接続する
- [ ] `x-links.tsv` を見直し、再参照したものに印を付ける仕組みを決める
