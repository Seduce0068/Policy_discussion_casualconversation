---
type: Note
title: "DSH ハーネス再構築手順（ゼロからの復元）"
description: "新しいマシンで DSH ハーネス・MCP・認証ゲート・運用 timer を復元するための 9 章手順。コピーするものと再生成するものを区別する。"
tags:
  - dsh
  - runbook
  - restore
  - infrastructure
generated:
  by: "dsh"
  at: "2026-12-06T13:25:00+09:00"
status: "review"
---

## 目的と前提

新しいマシンで、現在の DSH ハーネス環境を**ゼロから復元**するための手順。
既存の `backup-restore.md` は DB と設定の中身を戻すが、**環境の組み立て方**は扱っていない。

- 対象: 同一ユーザー名（`<user>`）、同一アーキテクチャ（x86_64）、同一ホームパスを前提。
- 変える場合は、unit / YAML / scripts の絶対パスを全数置換する必要がある。
- 推定作業時間: **3.5〜5 時間**。
- 秘密値は本文に書かない。値は `dsh.env` などの実ファイルに置く。

## コピーと再生成の原則

| 区分 | 対象 | 方針 |
| --- | --- | --- |
| **設定・状態・秘密** | `cordis.patch.yml`、`pocket-id.db`、`dsh.env`、systemd unit、`~/.agents/`、`~/.config/opencode/` | **コピー** |
| **依存ツリー・実行基盤** | `node_modules`、pipx venv、Docker コンテナ、`dsh-token.txt`、speech-to-text モデル | **再生成** |

## 第 0 章: 移行前の棚卸しと持ち出し素材の確認

| 項目 | コピー | 再生成 | 罠 |
| --- | --- | --- | --- |
| バックアップ | `auto-*` アーカイブ（`config.tar.gz`、`repos.tar.gz`、停止取得済み `pocket-id.db`） | 新マシンのホスト情報メモ | Pocket ID DB を稼働中コピーすると WAL 不整合 |
| 秘密鍵 | `ENCRYPTION_KEY.age`、`dsh.env`、`passkey-gateway` の `*.env*` | — | 設定アーカイブに含まれず持ち出し漏れ |

**検証**:

```bash
sha256sum -c SHA256SUMS
sqlite3 pocket-id.db 'PRAGMA integrity_check;'   # ok
age --decrypt -i key.txt ENCRYPTION_KEY.age      # 復号テスト
```

## 第 1 章: OS 基盤・ユーザー権限・ランタイム構築

| 項目 | コピー | 再生成 |
| --- | --- | --- |
| 権限 | `sudoers.d/50-dsh-root-helper`、`99-<user>-nopasswd.disabled`（対話 sudo を維持） | — |
| スクリプト | `scripts/root-helper.sh` | — |
| パッケージ | — | `docker`、`fuse3`、`age`、`jq`、`gh`、Node v26、pnpm、Rust、pipx |
| バイナリ | `~/.local/bin/` の自作（同一 arch 時） | `cloudflared`、`rustxng`（異 arch 時は再ビルド） |

**罠**:

- `loginctl enable-linger` を忘れると、ログアウトで user unit と timer が全停止する。
- ホスト RAM が 4 GiB 未満だと DSH 起動時（~3.6 GiB）に OOM する。

**検証**:

```bash
loginctl show-user "$USER" -p Linger   # Linger=yes
node -v; pnpm -v; rust-script -V; docker compose version
sudo visudo -c
```

## 第 2 章: 秘密情報・認証鍵・CLI ログイン

| 項目 | コピー | 再生成 |
| --- | --- | --- |
| 環境変数 | `~/.config/opencode/dsh.env`（0600） | — |
| 秘密ディレクトリ | `~/.config/opencode/secrets/`、`deepai.key` | — |
| 暗号鍵 | `ENCRYPTION_KEY`（復号後 0600） | — |
| CLI 認証 | — | `gh auth login`、`gcloud auth login` |

**罠**: `.env` の権限が緩い、改行コードやクォート破損で `EnvironmentFile` が失敗する。`ENCRYPTION_KEY` が 1 文字違うと Pocket ID が起動しない。

**検証**:

```bash
stat -c '%a %n' ~/.config/opencode/dsh.env   # 600
gh auth status
```

## 第 3 章: エージェント設定とグローバル設定リポジトリ

| リポジトリ | 復元方法 |
| --- | --- |
| `~/.agents/` | `git clone https://github.com/Seduce0068/agents.git` |
| `~/.config/opencode/` | `git clone https://github.com/Seduce0068/grobalOpencodeSettings.git` |

**罠**: `dsh.env`（gitignore 対象）を clone が上書きしないよう、第 2 章の後に clone する。

**検証**:

```bash
ls ~/.agents/references/*.md | wc -l   # 参考値（現環境 33）
ls ~/.agents/skills | wc -l             # 参考値（現環境 72、PR head 34）
git -C ~/.agents status
```

## 第 4 章: DSH 本体・プラグイン・プロファイル

| 項目 | コピー | 再生成 |
| --- | --- | --- |
| DSH 本体 | — | `npm i -g @deepseek-ai/dsh@0.2.3-alpha.3` |
| 設定 | `~/.dsh/cordis.patch.yml`（200KB） | — |
| profile | `profiles/web/cordis.patch.yml`、`cordis.yml`、`package.json`、lock | — |
| プラグイン | `~/.dsh/plugins/`（`dsh-enough` 等） | — |
| スクリプト | `~/.dsh/scripts/` | — |
| 依存 | — | `pnpm install --frozen-lockfile` |

**罠**:

- `node_modules` を丸コピーするとネイティブアドオンの ABI 不一致でクラッシュする。
- `cordis.patch.yml` の `!!js` 引用ミスは全プロファイル起動不能になる。
- `dsh-samesite-lax.sh` の適用パスはバージョン差でズレる。

**検証**:

```bash
dsh --version   # 0.2.3-alpha.3
DSH_HOME=~/.dsh dsh --profile web --dump-config >/dev/null   # exit 0
```

## 第 5 章: MCP 群と補助デーモン・mcpfs

| 系統 | 直接 | mcpfs 経由 |
| --- | --- | --- |
| MCP | github / jarvis / rustxng / tavily / context7 / notebooklm | exa / memory / firefox / playwright |

| 項目 | コピー | 再生成 |
| --- | --- | --- |
| unit | `rustxng.service`、`rustxng-search.service`、`mcpfs-mount.service` | — |
| ブリッジ | `~/.local/bin/tavily-mcp-bridge.py` | — |
| NotebookLM | — | `pipx install notebooklm-mcp-cli` + `nlm login` |
| mcpfs | — | 初回 `npx` 展開（`TimeoutStartSec=900`） |

**罠**:

- mcpfs の初回起動は `npx` 取得で数分かかる。
- stale FUSE マウントで再起動に失敗する（`ExecStopPost=-/usr/bin/fusermount3 -u` が必要）。
- `firefox` MCP はプロファイルと bundle の 2 箇所に定義があり二重起動しやすい。
- `rustxng` の公開用（29484 `standard`）と私用（29483 `full`）を混同しやすい。

**検証**:

```bash
systemctl --user is-active rustxng rustxng-search mcpfs-mount
ls ~/.local/share/mcpfs/mnt/tools
rust-script ~/.agents/bin/mcp-sync.rs --check-dsh
```

## 第 6 章: DSH Web の起動

| 項目 | 内容 |
| --- | --- |
| unit | `dsh-web-agentrouter.service`、`dsh-notify@.service` |
| 必須 env | `DSH_HOME`、`NODE_OPTIONS=--max-old-space-size=6144`、`EnvironmentFile` |
| 必須設定 | `KillMode=mixed`、`TimeoutStopSec=300` |

**罠**:

- `--max-old-space-size` を落とすと起動直後に V8 OOM。
- `KillMode=control-group` に戻すと再起動でターンが切断される。
- `--trusted-host` の LAN IP を新マシンの値へ更新する。

**検証**:

```bash
systemctl --user is-active dsh-web-agentrouter
ss -ltnp | grep 3081
journalctl --user -u dsh-web-agentrouter | tail -20
```

## 第 7 章: 認証ゲートと Cloudflare Tunnel

| 項目 | コピー | 再生成 |
| --- | --- | --- |
| passkey-gateway | 一式（`trial/`、`scripts/`） | Docker イメージ |
| Pocket ID | 整合済み `pocket-id.db`（`-wal`/`-shm` 含む） | — |
| unit | `dsh-passkey-stack.service`（**system**）、`dsh-token-export.service` | — |
| Tunnel | `~/.cloudflared/config.yml` | — |
| トークン | — | `dsh-token.txt`（`dsh-token-export` が再生成） |

**罠**:

- `dsh-passkey-stack.service` は **system unit**（user ではない）。
- 旧マシンの `cloudflared` が動いたままだと Tunnel に二重接続する。
- token 方式の `cloudflared` はローカル `config.yml` の ingress が無効。
- `dsh-token-export`（10 秒 timer）が未稼働だと DSH 再起動後に 401/403。

**検証**:

```bash
sudo systemctl is-active dsh-passkey-stack
curl -s http://127.0.0.1:20242/ready
curl -s -o /dev/null -w '%{http_code}\n' https://app.serpent.pp.ua/   # 302
```

## 第 8 章: 運用 timer 群の段階的有効化

| 群 | timer |
| --- | --- |
| 監視・保護 | `dsh-gate-guard`、`dsh-passkey-watchdog`、`dsh-health-report`、`dsh-selftest` |
| 更新・評価 | `dsh-update`、`dsh-plugin-update`、`dsh-behavioral-evals`、`ai-env-*` |
| バックアップ | `dsh-backup-offsite`、`dsh-backup-verify` |

**罠**:

- `dsh-update` を先に有効化すると、検証基準の `0.2.3-alpha.3` から自動更新される。
- `.bak-*` / `.disabled-*` を誤って有効化しない。
- 外付けディスク未接続で `dsh-backup-offsite` を動かすと SKIP または誤世代押し出し。

**検証**:

```bash
systemctl --user list-timers --all
~/.dsh/scripts/health-report.sh
```

## 第 9 章: 総合 E2E 検証と切り離し

| 手順 | 内容 | 合格基準 |
| --- | --- | --- |
| 1 | 外部端末から Passkey 認証 | `https://app.serpent.pp.ua/` にログインでき、チャットが応答 |
| 2 | MCP 実行 | 直接 MCP と mcpfs 経由のツールが両方動く |
| 3 | 再起動耐性 | `sudo reboot` 後にログインなしで全サービスが復旧 |
| 4 | 旧マシン停止 | `cloudflared`、`dsh-backup-offsite`、通知系 timer を停止 |

## 参照

- `passkey-gateway/docs/backup-restore.md`（DB のリストア）
- `~/.agents/references/mcp.md`（MCP の同期・ルーティング）
- `~/.agents/references/context-management.md`（セッションの復元）
