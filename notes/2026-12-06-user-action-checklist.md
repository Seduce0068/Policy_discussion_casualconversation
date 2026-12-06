---
type: Note
title: "ユーザー操作が必要な残タスクの手順（2026-12-06）"
description: "エージェントが実行できない、ユーザーの操作・判断が必要な残タスクの具体的な手順と合格条件"
tags:
  - todo
  - runbook
  - manual-steps
generated:
  by: "dsh"
  at: "2026-12-06T14:25:00+09:00"
status: "review"
---

## 一覧

| # | タスク | 種別 | 所要 | 期限 |
| --- | --- | --- | --- | --- |
| 1 | Colab の agy サインイン | ブラウザ認証 | 5 分 | なし |
| 2 | WAF Managed Rules の Block 切替 | ダッシュボード操作 | 10 分 | 2026-12-05 以降 |
| 3 | Muse kit Phase 0-1 の採否 | 判断 | 15 分 | **2026-12-11** |
| 4 | zcode の Z.AI API キーローテーション | 管理画面 | 10 分 | なし |
| 5 | dsh-mobile 1.0.21 の実機確認 | 実機操作 | 15 分 | なし |
| 6 | バックアップの実リストア試験 | 判断 + 実行 | 45 分 | なし |
| 7 | リモートバックアップの用意 | サービス選定 | 60 分 | なし |

## 1. Colab の agy サインイン

**何をするか**: Colab の VM 上で `agy` を認証する。ローカルの ADC は Colab VM には引き継がれない。

```bash
# 1. GPU セッションを立てる
colab --auth adc new --gpu T4

# 2. セッション ID を控える（出力の最初の行）

# 3. VM 上で agy を入れて認証する
colab exec <session-id> -- bash -lc 'curl -fsSL https://antigravity.google/install.sh | sh'
colab exec <session-id> -- bash -lc '~/.antigravity/bin/agy auth login'
```

`agy auth login` が表示する URL をブラウザで開き、コードを貼る。

**合格条件**: `colab exec <id> -- ~/.antigravity/bin/agy usage` が残量を返す。

**注意**: T4 は 1 時間あたり約 1.76 compute units。残高 199.76 で約 113 時間分。

## 2. WAF Managed Rules の Block 切替

**何をするか**: Cloudflare の Managed Rules を Log から Block に変える。

1. Cloudflare ダッシュボード → 対象ゾーン → Security → WAF → Managed rules
2. 「Cloudflare Managed Ruleset」の Action を **Log** から **Block** に変更
3. 24 時間、Security Events で誤検知（False Positive）を監視する

**合格条件**: 誤検知が 0 件、または除外ルールを設定済み。Security Events に Block の記録が出る。

**戻し方**: 同じ画面で Block → Log に戻す。変更は即時反映。

## 3. Muse kit Phase 0-1 の採否（期限 2026-12-11）

**何をするか**: `muse-kit` の Phase 0-1 を続けるか、止めるかを決める。

判断材料:

- Phase 0 の成果物が、既存の `~/.agents` の仕組みで代替できないか
- 維持コスト（更新・監査・ドキュメント）が見合うか
- 2026-12-11 までに Phase 1 の受け入れ条件を満たせるか

**選択肢**:

| 選択 | 意味 | 次の作業 |
| --- | --- | --- |
| **継続** | Phase 1 に進む | 受け入れ条件を todo.md に書き、期限を切る |
| **保留** | 判断を先送り | 延期理由と再評価日を記録 |
| **中止** | アーカイブする | `~/.agents/references/` に経緯を残し、導線を外す |

**合格条件**: どれかを選び、理由を 1 段落で記録する。

## 4. zcode の Z.AI API キーローテーション

**何をするか**: 診断出力に露出した可能性のあるキーを無効化し、新しいキーを発行する。

1. Z.AI の管理画面で既存キーを **Revoke**
2. 新しいキーを発行
3. `~/.config/opencode/dsh.env` の `ZAI_API_KEY` を差し替える
4. DSH を再起動する

```bash
# 差し替え後
systemctl --user restart dsh-web-agentrouter
```

**合格条件**: `zcode` が新キーで動作し、旧キーが 401 を返す。

**注意**: 露出の範囲を確認する。`~/.dsh/log/` や `journalctl --user` に旧キーが残っていれば別途消す。

## 5. dsh-mobile 1.0.21 の実機確認

**何をするか**: スマートフォンで `dsh-mobile` 1.0.21 を入れて動かす。

1. 実機に 1.0.21 をインストール
2. `https://app.serpent.pp.ua/` に Passkey でログイン
3. 以下を確認する
   - チャットの送受信
   - セッション一覧の表示
   - 通知（ntfy）
   - 画面回転・ダークモード

**合格条件**: 上記 4 項目が動作し、クラッシュログが出ない。

**報告してほしいこと**: 動いた / 動かない項目、エラーメッセージ、端末名と OS バージョン。

## 6. バックアップの実リストア試験

**何をするか**: 実際にバックアップから戻して、復元できることを確認する。

**注意**: 本番環境を壊さないため、**別ディレクトリまたは別ユーザーで**行う。

```bash
# 1. 最新のバックアップを確認
ls -lt /mnt/timeshift/backup/auto-* 2>/dev/null | head -3

# 2. 一時ディレクトリで展開する（本番には触らない）
mkdir -p /tmp/restore-drill && cd /tmp/restore-drill
tar -xzf /mnt/timeshift/backup/auto-<最新>/config.tar.gz

# 3. 中身の整合性を確認
ls -la ~/.dsh/cordis.patch.yml .config/opencode/dsh.env 2>/dev/null
sqlite3 .local/share/pocket-id/pocket-id.db 'PRAGMA integrity_check;'
```

**合格条件**: `integrity_check` が `ok`、主要ファイルが揃っている、`dsh --profile web --dump-config` が通る。

**判断が必要なこと**: 本番への適用までやるか、ドリルで止めるか。

## 7. リモートバックアップの用意

**何をするか**: 同一拠点でない暗号化バックアップ先を決める。

| 候補 | 費用 | 特徴 |
| --- | --- | --- |
| **Cloudflare R2** | 10GB まで無料 | S3 互換。rclone で送れる |
| Backblaze B2 | 10GB まで無料 | 安い。rclone 対応 |
| GitHub の非公開リポジトリ | 無料 | 容量 1GB 制限。小さい設定のみ |
| 外付けディスクの別拠点保管 | 無料 | 物理。手動 |

**推奨**: Cloudflare R2（既に Cloudflare を使っているため、認証の追加が少ない）。

**決めてほしいこと**: どれを使うか。決まれば、`rclone` の設定と timer は私が作る。

## 私が待っていること

| # | 待ち内容 |
| --- | --- |
| 1 | Colab の agy 認証（ブラウザ操作） |
| 2 | WAF の Block 切替（ダッシュボード） |
| 3 | Muse kit の採否（判断） |
| 4 | Z.AI キーのローテーション（管理画面） |
| 5 | dsh-mobile の実機結果（報告） |
| 6 | リストア試験を本番までやるか（判断） |
| 7 | リモートバックアップのサービス選定（判断） |
