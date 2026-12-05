---
type: Note
title: "mcpfs による MCP ツール定義のコンテキスト削減"
description: "OpenAI の mcpfs を一次資料と実測で確認し、DSH の MCP ツール定義がプロンプトを圧迫する問題に対して使えるか、制約と適用案を整理する。"
tags:
  - mcp
  - mcpfs
  - context
  - token
  - harness
generated:
  by: dsh
  at: "2026-12-05T13:20:00+09:00"
status: "draft"
---

## 結論

- [mcpfs](https://github.com/openai/mcpfs) は MCP サーバーを**読み取り専用ファイルシステム**として
  マウントする Rust 製ツール（Apache-2.0）。ツールは実行可能な Bash スクリプトになり、
  スキーマはヘッダコメントとして読める。全ツールのスキーマをプロンプトへ載せずに済む。
- この環境で実際にビルド・マウント・検索・実行まで通した。前提（`/dev/fuse`、`fusermount3`、
  cargo、openssl dev）はすべて満たしていた。
- DSH は 12 の MCP 名前空間で**約 180 ツール**をプロンプトに載せている。
  mcpfs はこの固定コストを削れるが、**常用ツールまで移すと発見コストが上回る**。
  常用は直接 MCP、低頻度だけ mcpfs というハイブリッドが妥当。
- ただし mcpfs 自身が「developer demo and is not production ready」と明記している。
  設定変更は実運用の安定性と引き換えになる。

## 出典と一次情報

- 発端: [@yokawasa の投稿](https://x.com/yokawasa/status/2129000945334051199)（2026-12-05 08:52）。
  「MCP サーバーをファイルシステムに mount すればエージェントが ls やコマンド実行で
  ツールを発見・実行できるようになり、全ツールのスキーマを最初からコンテキストに入れなくて
  済むのでトークン節約になる」。
- リポジトリ: [openai/mcpfs](https://github.com/openai/mcpfs)。
  2026-12-01 の初回公開コミット `48b359f`、Rust、Apache-2.0、スター 320、issue 1（2026-12-05 時点）。
- README の原文: 「mcpfs is a developer demo and is not production ready. Only use it with
  MCP servers you trust.」「Mounting a server processes its catalog immediately, before you
  open a file or run a tool. A slow or faulty server can delay startup for every server on
  the same mount.」

## 実測（2026-12-05、この環境）

- `cargo build --workspace --locked --release` は 1 分 08 秒で成功。
  成果物は `mcpfs-fusefs` / `mcpfs-virtiofs` / `mcpfs` の 3 バイナリ。
- `mcpfs-fusefs mount stdio:// /tmp/mcpmount -- python3 tests/mcp_server.py` でマウント成功。
  `/dev/fuse` と `fusermount3` 3.18.2 が必要で、この環境は両方あった。
- マウント直後の構成は `resources/`、`search`、`skills/`、`tools/` の 4 つ。
  `tools/` に fixture の 6 ツールが並んだ。
- ツールを `head` で開くと NAME / DESCRIPTION / SYNOPSIS / OPTIONS / INPUT SCHEMA /
  OUTPUT SCHEMA がコメントとして読めた。**ツールを実行せずにスキーマだけ読める**。
- `search --tools 'return the arguments'` でカタログをローカル検索できた（MCP リクエスト不要）。
- `resources/foo/a/b/c` を `dd` で読むと `foo://a/b/c` が返った。
- `tools/do_stuff --foo 7` を実行すると `{"foo":7}` が返り、終了コード 0。
- `fusermount3 -u` でアンマウントできた。
- 補足: `getfattr` が環境に無く、xattr（`user.mcp.input_schema` 等）は確認できなかった。

## DSH 側の現状

- `~/.dsh/cordis.patch.yml` に 12 の MCP サーバー定義がある。
  chrome-devtools / context7 / exa / firefox / github / jarvis / memory /
  opencode_console / playwright / rustxng / tavily / web_search。
- ツール数は概算 180。1 セッションで実際に使うのは数個から十数個で、
  残りはスキーマだけがプロンプトに載る。
- 前回の Antigravity 実測では「ACP_OK と返せ」だけで入力 25,120 トークンだった。
  同じ規模の固定コストが MCP ツール定義にも存在する。
- DSH の MCP クライアントは OAuth 非対応（`cordis.patch.yml` のコメントに記載）。
  mcpfs も interactive OAuth をファイルへマップしないため、この制約は解消しない。

## 適用案

| 案 | 内容 | 利点 | 欠点 |
| --- | --- | --- | --- |
| 全部移す | 12 サーバーを mcpfs へ集約し、MCP 設定を空にする | 固定コストが最小 | 発見コストが毎回かかる。承認 UI を失う。demo 依存 |
| ハイブリッド | 常用（web_search、context7、github）は MCP、低頻度（chrome-devtools、playwright、jarvis、memory、opencode_console）は mcpfs | 固定コストを数千トークン削れる | 2 経路の運用が要る |
| 現状維持 | mcpfs は試すだけ | 安定 | 固定コストは残る |

- 最初に試すならハイブリッド。低頻度の 5 サーバーを外すだけで、
  その分のスキーマがプロンプトから消える。
- mcpfs は MCP サーバーではないため、DSH の MCP 設定には登録しない。
  マウントを維持するプロセスを用意し、bash ツールから `ls` / `cat` / 実行する。
- マウントは前景で動き続ける。常駐させるならユーザー領域の systemd unit か、
  ターミナルセッションで保持する。配置は破壊的変更ではないが、常駐化は設定変更として扱う。

## 制約

- **production ready ではない**。README が developer demo と明言し、信頼できる MCP サーバー
  だけに使えと警告する。マウント時に全カタログを処理するため、遅いサーバーが全体を遅らせる。
- **読み取り専用**。書き込み系の MCP ツールはファイルとして扱えても、FS 経由の書き込みはない。
- **名前とスキーマの更新は remount のみ**。ツールが増減したらマウントし直す。
- **マッピングされない機能**: prompts、sampling、interactive elicitation、interactive OAuth。
- **予算**: 全サーバー合計で 262,144 ノード、カタログ 64 MiB、ツールヘルプ 64 KiB、
  引数 8 MiB。超えるとマウントが失敗する。
- **ツールは Bash スクリプト**。実行権限を持つプロセスはバックエンドの MCP 資格情報で
  動ける。信頼境界は mcpfs ではなく呼び出し側にある。
- 資源キャッシュは 256 エントリ / 16 MiB / 30 秒 TTL。ツール呼び出しごとに MCP リクエストが飛ぶ。
- HTTP で bearer token を送るなら `https://` 必須（`http://` は平文）。

## 未確認

- DSH のプロンプトに実際に載っている MCP ツール定義のトークン数は未計測。
  ツール数からの概算であり、正確な削減量は測っていない。
- mcpfs 経由のツール実行が DSH の承認フローとどう噛み合うかは未検証。
  bash ツールの承認に乗るため、MCP ツール単位の許可は失われる。
- stdio の MCP サーバーを複数同時にマウントしたときの起動時間は未計測。

## 参照

- [openai/mcpfs](https://github.com/openai/mcpfs)（README、Apache-2.0）
- [@yokawasa の投稿](https://x.com/yokawasa/status/2129000945334051199)
- [Antigravity の固定コスト実測](2026-12-05-gemini-quota-boundaries.md)（同種のトークン問題）
- [ハーネス設計 15 本の棚卸し統合](2026-12-05-harness-docs-consolidation.md)
