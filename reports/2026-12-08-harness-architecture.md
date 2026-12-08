---
type: Report
title: "ハーネス全体の構造とフロー"
description: "DSH・opencode・agy を中心としたハーネスの構成、実行フロー、依存関係、バックアップの全体図"
tags:
  - harness
  - architecture
  - diagram
  - dsh
generated:
  by: dsh
  at: "2026-12-08T16:34:23+09:00"
status: approved
---

## 概要

このマシンで動くエージェントハーネスの全体像を、構造・実行フロー・依存関係・バックアップの 4 観点で図示する。
図は Mermaid で、GitHub と DSH の Markdown 表示でそのまま描画できる。

## 1. ハーネス全体構造

```mermaid
graph TD
  subgraph 端末
    PC["Kubuntu PC<br/>onoderakeita"]
    PH["Android SM-S948Q"]
    CB["Colab VM"]
  end
  subgraph 入口認証["入口・認証"]
    CF["cloudflared<br/>app.serpent.pp.ua"]
    OA["oauth2-proxy + Pocket ID<br/>id.serpent.pp.ua"]
    WEB["DSH Web :3080"]
  end
  subgraph ハーネス
    DSH["DSH<br/>--profile web"]
    OC["opencode"]
    AGY["agy (Antigravity)"]
    GEM["Gemini アプリ / Muse"]
  end
  subgraph 正本
    A1["~/.agents<br/>AGENTS.md・skills・mcp.json"]
    A2["~/.config/opencode<br/>scripts・opencode.jsonc"]
    A3["~/home-config<br/>systemd・設定コピー"]
  end
  subgraph モデル供給
    OG["opencode-go<br/>subq / iceman / beam"]
    CG["console-google ほか<br/>Gemini 4 系"]
    AMD["AMD Radeon<br/>llama.cpp"]
  end
  subgraph ゲート
    PG["policy-guard<br/>Lean 4"]
    BL["betterleaks"]
    MD["markdownlint / okf-validate"]
  end
  subgraph 外部
    GH["GitHub"]
    R2["Cloudflare R2"]
    GD["Google Drive"]
    OCC["OpenCode Console"]
  end
  PC --> CF --> OA --> WEB
  WEB --> DSH
  PH --> CF
  DSH --> OC
  DSH --> AGY
  AGY --> GEM
  DSH --> OG
  DSH --> CG
  DSH --> AMD
  OC --> OG
  AGY --> CG
  A1 --> DSH
  A2 --> OC
  A3 -. 同期 .-> PC
  DSH --> PG
  A1 --> GH
  R2 --> GD
  DSH --> OCC
```

## 2. 1 ターンの実行フロー（ツール呼び出しのゲート）

```mermaid
flowchart LR
  U["ユーザー入力<br/>Web / CLI"] --> S["DSH セッション<br/>agent + system prompt"]
  S --> L["LLM 呼び出し<br/>provider / model"]
  L -->|テキスト| R["応答を返す"]
  L -->|tool call| H{"PreToolUse hook<br/>dsh-policy-hook.rs"}
  H -->|allow| T["ツール実行<br/>bash / read / MCP"]
  H -->|ask / deny| X["拒否<br/>承認無効時は自動拒否"]
  T --> S
  X --> S
```

## 3. 依存リポジトリ・外部コンポーネント

ローカルの正本リポジトリだけでなく、そこから参照・実行される依存も含めた層。

```mermaid
graph TD
  subgraph ローカル正本["ローカル正本リポジトリ"]
    AG["~/.agents"]
    OP["~/.config/opencode"]
    HC["~/home-config"]
    MG["~/muse-hub"]
    WS["workspace プロジェクト<br/>passkey-gateway / policy-guard /<br/>gram / knowledge / rag_poc /<br/>pc-bridge-mcp / dsh-config-export"]
  end
  subgraph 実行環境["実行環境（goto install）"]
    DSHI["DSH npm install<br/>~/.npm-global/lib/node_modules/@deepseek-ai"]
    RS["rust-script + cargo<br/>~/.cargo"]
    MISE["mise<br/>fnox / node / go 等"]
    UV["uv / pipx<br/>Python ツール"]
    MCPFS["mcpfs FUSE マウント<br/>~/.local/share/mcpfs/mnt"]
  end
  subgraph 外部依存["外部の依存リポジトリ・サービス"]
    DN["TwiObliv0vx/dsh-enough<br/>~/.dsh/plugins/dsh-enough"]
    AZ["azure-skills ほか<br/>~/.agents/skills / skills-azure"]
    CR["crates.io<br/>serde_json / rusqlite 等"]
    GH2["GitHub<br/>Seduce0068/*"]
    SVC["外部サービス<br/>OpenCode Console・R2・Drive・<br/>Tavily・Exa・Context7"]
  end
  AG --> DSHI
  OP --> RS
  HC --> MISE
  MG --> UV
  WS --> CR
  DSHI --> MCPFS
  DSHI --> DN
  AG --> AZ
  AG --> GH2
  OP --> GH2
  HC --> GH2
  MG --> GH2
  WS --> GH2
  DSHI --> SVC
```

## 4. 設定の正本と反映

```mermaid
flowchart TD
  MCP["mcp.json<br/>（正本・git 管理外）"] --> MS["mcp-sync.rs"]
  MS --> DP["DSH プロファイル<br/>cordis.patch.yml"]
  MS --> OJ["opencode.jsonc"]
  AGENTS2["agents/*.md"] --> AS2["agents-sync.rs"]
  AS2 --> OA2["opencode agents"]
  AS2 --> DP2["DSH プリセット<br/>(generated/dsh)"]
  SK2["skills/"] --> EH["各ハーネスへ配置"]
  HC2["home-config<br/>systemd・設定"] --> SY["sync.rs --check/--apply"]
  SY --> LIVE2["実ファイル"]
```

## 5. バックアップと版管理

```mermaid
flowchart LR
  subgraph 設定
    L1["~/.dsh 設定・認証"]
    L2["~/.dsh-agentrouter"]
    L3["~/.config/opencode 設定"]
    L4["~/.agents"]
    L5["userscripts / references"]
  end
  subgraph バックアップ
    B1["backup-r2.rs<br/>restic"]
    B2["backup-gdrive.sh<br/>restic"]
  end
  subgraph 保存先
    S1["Cloudflare R2"]
    S2["Google Drive 5TB"]
  end
  L1 --> B1
  L2 --> B1
  L3 --> B1
  L4 --> B1
  L5 --> B1
  L1 --> B2
  L2 --> B2
  L3 --> B2
  L4 --> B2
  L5 --> B2
  B1 --> S1
  B2 --> S2
```

## 補足

- 端末は PC・Android・Colab VM の 3 種で、いずれも同じ外部入口（cloudflared + oauth2-proxy）から DSH Web に入る。
- 依存のうち、`~/.npm-global` の DSH 本体・`mise`・`uv` などの実行環境は「インストール物」であり、設定の正本はローカル正本リポジトリ側にある。
- `mcp.json` と `opencode.jsonc` は環境依存のため `.gitignore` 対象で、`home-config` の restic バックアップか手動コピーで保全する。
