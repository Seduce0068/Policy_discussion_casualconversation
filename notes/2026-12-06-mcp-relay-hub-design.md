---
type: Note
title: "mcp-relay 全 MCP 集約ハブの設計"
description: "Gemini アプリの @ 1 回で全 MCP ツールへ到達するための集約ハブ設計。名前空間・ハイブリッド公開・認可境界・認証集約の 4 要件を定義する。"
tags:
  - mcp
  - relay
  - design
  - gemini
  - oauth
generated:
  by: "dsh"
  at: "2026-12-06T03:00:00+09:00"
status: "review"
---

## 背景

Gemini アプリでは、登録・認証済みのカスタムアプリでも**スレッド内で `@` 指定するまでツール定義が注入されない**（2026-12-06 実測）。MCP を複数登録すると、`@` を毎回複数回打つ必要がある。

`mcp-relay` を**単一の集約ハブ**に拡張すれば、`@` 1 回で全ツールへ到達できる。本ノートはその設計要件を定義する。

## 現状の構成

```text
Gemini アプリ
 ├ mcp.serpent.pp.ua/mcp        → Home Assistant（29 ツール）
 ├ jarvis-gw.serpent.pp.ua/mcp  → jarvis（5 ツール）
 ├ memory-gw.serpent.pp.ua/mcp  → memory（9 ツール）
 ├ mcp.tavily.com/mcp           → Tavily（直接）
 └ mcp.context7.com/mcp         → Context7（直接）
```

**問題**: 5 本の `@` を打ち分ける必要があり、ツール定義の総量も分散している。

## 設計要件 1: 名前空間と役割分離

### 名前空間

| 接頭辞 | バックエンド | ツール数 |
| --- | --- | --- |
| `memory__*` | memory MCP | 9 |
| `ha__*` | Home Assistant | 29 |
| `context7__*` | Context7 | 2 |
| `deepwiki__*` | DeepWiki | 3 |
| `tavily__*` | Tavily | 4 |
| `exa__*` | Exa | 5 |

**衝突防止**: 同名ツール（`search` など）があっても接頭辞で区別する。

### 4 系統の役割分離

| 系統 | 役割 | 使う場面 |
| --- | --- | --- |
| **標準 Web 検索** | 一般情報・一次 URL | 最新ニュース、公式ページの発見 |
| **Context7** | 公式 API ドキュメント | ライブラリの API 仕様確認 |
| **Tavily** | URL 抽出・巡回・調査 | 特定ページの全文取得、多段クロール |
| **Exa** | セマンティック深掘り・一覧化 | 概念検索、類似ページの発見 |

**description で明確に分離する**。例:

```text
tavily__extract: 特定 URL の本文を抽出する。ページ全体を読みたいときに使う。
exa__search: 概念的な類似ページを探す。キーワードが曖昧なときに使う。
```

## 設計要件 2: ハイブリッド公開（定義肥大対策）

### 問題

全 52 ツールを直接公開すると、ツール定義だけで数万トークンを消費する。Gemini アプリのコンテキストを圧迫する。

### 解決: 2 層公開

| 層 | ツール | 公開方法 |
| --- | --- | --- |
| **第 1 層（高頻度）** | `memory__*`（9）+ `ha__GetLiveContext` など主要 5 | **直接公開**（14 ツール） |
| **第 2 層（低頻度）** | 残り 38 ツール | **`search_tools` / `call_tool` ファサード** |

### ファサードの仕様

```text
search_tools(query: string, limit?: number) -> ToolSummary[]
  - 名前・説明・引数スキーマの要約を返す
  - 例: search_tools("照明を操作") → ha__light__HassLightSet

call_tool(name: string, arguments: object) -> Result
  - 許可リストで検証してから実行
  - 未知のツールは 400
```

**mcpfs と同思想**（発見と実行を分離）。

## 設計要件 3: 認可境界と部分障害耐性

### 認可境界の維持

既存の Worker 側 allowlist を**そのまま維持**する。

| バックエンド | 許可 | 拒否 |
| --- | --- | --- |
| Home Assistant | 読み取り 24 + 書き込み 5 | `config__*` の破壊的操作 |
| jarvis | `filesystem.list/read`、`git.diff/status` | `shell.execute`、`filesystem.write` |
| memory | 9 ツール全て | なし |
| Tavily / Exa / Context7 | 読み取りのみ | なし |

### 部分障害耐性

```text
下流バックエンドごとに独立したタイムアウト
  - memory:   5 秒
  - HA:       10 秒
  - jarvis:   10 秒
  - Tavily:   15 秒
  - Exa:      15 秒
  - Context7: 10 秒
```

**部分失敗レスポンス**:

```json
{
  "ok": false,
  "backend": "ha",
  "error": "timeout after 10s",
  "partial": [
    {"backend": "memory", "ok": true},
    {"backend": "tavily", "ok": true}
  ]
}
```

1 つのバックエンドが落ちても、他は応答する。

## 設計要件 4: 認証の集約

### 現状

| バックエンド | 認証 |
| --- | --- |
| HA | Bearer（長期トークン） |
| jarvis | Cloudflare Access（サービス トークン） |
| memory | Bearer（`MEMORY_TOKEN`） |
| Tavily | API キー or keyless |
| Exa | API キー |
| Context7 | keyless |

### 集約後

```text
Gemini アプリ
 └ OAuth 2.1（1 本）
   → mcp-relay ハブ
       ├ HA:      Worker Secrets から Bearer を注入
       ├ jarvis:  Worker Secrets から Access ヘッダを注入
       ├ memory:  Worker Secrets から Bearer を注入
       ├ Tavily:  Worker Secrets から API キーを注入
       ├ Exa:     Worker Secrets から API キーを注入
       └ Context7: keyless（そのまま）
```

**Gemini アプリ側は `mcp-relay` への OAuth 1 本**に統一。外部 MCP のキーは Worker Secrets に閉じ込める。

### Secrets の管理

| Secret | 用途 |
| --- | --- |
| `HA_TOKEN` | Home Assistant |
| `JARVIS_ACCESS_TOKEN` | jarvis |
| `MEMORY_TOKEN` | memory |
| `TAVILY_API_KEY` | Tavily |
| `EXA_API_KEY` | Exa |
| `APPROVAL_CODE` | OAuth 承認コード |
| `HMAC_KEY` | トークン署名 |

`wrangler secret put` で登録し、コードには書かない。

## R3 補完: Worker の現状（2026-12-06 実測）

`workers/mcp-gateway/worker.js`（300 行）の構造を確認した。

| 関数 | 役割 |
| --- | --- |
| `b64url` / `b64urlDecode` | Base64url エンコード |
| `hmac` / `signToken` / `verifyToken` | HMAC 署名のステートレストークン |
| `authServerMetadata` / `protectedResourceMetadata` | OAuth メタデータ |
| `authorizePage` | 承認コード入力画面 |
| `guardRequest` | 許可リストの検証 |
| `filterResponse` / `filterBody` | レスポンスのフィルタ |
| `checkRate` | per-IP レート制限（120 req/10s） |

### 実装への示唆

1. **`guardRequest` の拡張が最小の変更点**: 名前空間の接頭辞を剥がしてから許可リストと照合する。
2. **`filterResponse` はそのまま使える**: レスポンスのフィルタは名前空間に依存しない。
3. **ファサードの追加は `fetch` のルーティングに 2 メソッドを足すだけ**: `search_tools` と `call_tool` を `tools/call` の中で分岐させる。
4. **HMAC 署名のステートレス方式は維持**: トークンにバックエンド情報を載せれば、KV 不要のまま集約できる。

## 実装計画

| 段階 | 内容 | 確認 |
| --- | --- | --- |
| **Phase 1** | 名前空間の追加（`memory__*`、`ha__*` など） | `tools/list` で接頭辞を確認 |
| **Phase 2** | ファサード（`search_tools` / `call_tool`）の追加 | 2 ツールで全ツールに到達できるか |
| **Phase 3** | 下流バックエンドの統合（memory → HA → jarvis の順） | 部分障害テスト |
| **Phase 4** | Tavily / Exa / Context7 の統合 | 役割分離の確認 |
| **Phase 5** | 認証の集約（OAuth 1 本化） | Gemini アプリで `@` 1 回 |

## R4 指摘と R5 反映（2026-12-06）

サブエージェントが失敗したため、親が R4 を代替実行した。採用した指摘は次の 3 点。

### 指摘 1（高）: 第 2 層が許可リストを迂回する危険

**問題**: `call_tool` が内部で `guardRequest` を通さずに下流へ転送すると、許可リストを迂回できる。

**対策**: `call_tool` の実装で必ず `guardRequest(name, allow)` を先に呼ぶ。設計ノートに明記する。

```text
call_tool(name, args):
  1. name を名前空間で分割（例: "ha__light__HassLightSet" → backend="ha", tool="light__HassLightSet"）
  2. backend の allowlist で guardRequest を実行
  3. 通過した場合のみ下流へ転送
  4. 拒否時は 400 {"error": "tool not allowed", "name": name}
```

### 指摘 2（中）: レート制限の合算

**問題**: ハブが 1 本になると、全バックエンドのリクエストが同じ per-IP カウンタに集まる。1 バックエンドの過剰利用が他を巻き込む。

**対策**: レート制限を**バックエンド別**に分ける。

```text
- ハブ全体: 120 req/10s（現状維持）
- memory:   30 req/10s
- HA:       60 req/10s
- jarvis:   20 req/10s
- Tavily:   20 req/10s
- Exa:      10 req/10s
- Context7: 10 req/10s
```

### 指摘 3（中）: Gemini アプリ側の `@` 仕様が未検証

**問題**: `@` 1 回で全ツールに到達できるかは、Gemini アプリの実装依存。設計ノートの前提が崩れる可能性がある。

**対策**: Phase 1 の完了時に、Gemini アプリで `@mcp-relay` を 1 回打って `tools/list` が 52 件返るか実測する。返らない場合はファサードを外す。

### 指摘 4（低）: ツール定義のキャッシュ

**問題**: ツール定義が大きいと、毎回の `tools/list` が遅い。

**対策**: Worker の `Cache API` で `tools/list` の結果を 5 分キャッシュする。ツール追加時は `?refresh=1` でバイパス。

## リスクと対策

| リスク | 対策 |
| --- | --- |
| ツール定義の肥大 | ファサードで第 2 層を隠す |
| 単一障害点 | バックエンドごとのタイムアウトと部分失敗 |
| 認証の複雑化 | Worker Secrets に閉じ込め、コードに書かない |
| Gemini アプリの `@` 仕様変更 | 仕様が変わったらファサードを外す |
| レート制限の競合 | バックエンドごとに独立したカウンタ |

## 未決事項

| 項目 | 状態 |
| --- | --- |
| `deepwiki__*` の実体 | 未確認（ツール数 3 は推定） |
| Exa の MCP エンドポイント | 未確認（API キーが必要） |
| ファサードの引数スキーマ | 設計中 |
| 本番デプロイのタイミング | **ユーザー確認が必要** |

## 次のアクション

1. `workers/mcp-gateway/worker.js` の現状を読む（R3）
2. 名前空間の実装（Phase 1）
3. ファサードの設計（Phase 2）
4. ユーザー確認後にデプロイ

## 参照

- `passkey-gateway/docs/mcp-relay.md`（現状の構成）
- `passkey-gateway/workers/mcp-gateway/`（Worker の実体）
- `passkey-gateway/scripts/deploy-mcp-relay.sh`（デプロイ）
