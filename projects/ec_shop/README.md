# 🦀 Rusty Shop — Rust で作るミニ EC サイト

Axum + SQLite(sqlx) で作った、商品一覧・検索・カート・注文までひと通り動く EC サイトです。

## 起動

```sh
cd projects/ec_shop
cargo run
# → http://127.0.0.1:3000 をブラウザで開く
```

初回起動時に `shop.db`（SQLite）が作られ、サンプル商品 6 点が登録されます。
最初の状態に戻したいときは `shop.db` を消して再起動してください。

| 環境変数 | 既定値 | 内容 |
|---|---|---|
| `DATABASE_URL` | `sqlite://shop.db` | DB の場所 |
| `ADDR` | `127.0.0.1:3000` | 待ち受けアドレス |
| `RUST_LOG` | `info,tower_http=info` | ログの詳しさ |

## テスト

```sh
cargo test
```

- 単体テスト（`src/routes/orders.rs`）: 送料計算・入力チェック
- 統合テスト（`tests/api.rs`）: インメモリ DB で API を叩き、在庫減少・在庫不足時のロールバックなどを確認

## API

| メソッド | パス | 内容 |
|---|---|---|
| GET | `/api/products?q=キーワード` | 商品一覧（部分一致検索） |
| GET | `/api/products/{id}` | 商品詳細 |
| POST | `/api/orders` | 注文確定 |
| GET | `/api/orders/{id}` | 注文の確認 |

注文の例:

```sh
curl -X POST localhost:3000/api/orders -H 'content-type: application/json' \
  -d '{"customer_name":"フェリス","email":"ferris@example.com","items":[{"product_id":1,"quantity":2}]}'
```

エラー時は `{"error": "メッセージ"}` を返します（400 入力エラー / 404 見つからない / 409 在庫不足）。

## 構成

```
ec_shop/
├── migrations/0001_init.sql   テーブル定義 + 初期商品
├── src/
│   ├── main.rs                起動処理（設定読み込み・サーバー起動）
│   ├── lib.rs                 DB 初期化・ルーター組み立て・共有状態
│   ├── error.rs               AppError → JSON エラーレスポンス
│   ├── models.rs              Product / Order などのデータ型
│   └── routes/
│       ├── products.rs        商品 API
│       └── orders.rs          注文 API（トランザクション・送料計算）
├── static/                    フロントエンド（HTML / CSS / JS）
└── tests/api.rs               API の統合テスト
```

## 学べる Rust のポイント

- **`Result` と `?` によるエラー処理** — `From<sqlx::Error>` を実装して `?` で `AppError` に変換（`error.rs`）
- **トレイト実装** — `IntoResponse` を実装すると、ハンドラが `Result<_, AppError>` を返すだけでエラーレスポンスになる
- **async/await** — Tokio ランタイム上で動く非同期ハンドラ
- **トランザクション** — 在庫引き当てと注文登録をまとめて行い、途中で失敗したら全部取り消す（`orders.rs`）
- **共有状態** — `State<AppState>` で接続プールを各ハンドラに渡す
- **lib と bin の分離** — `app()` を lib に置くことで、サーバーを立てずにテストできる

## 仕様メモ

- 価格は税込・円（整数）で扱う
- 5,000 円以上で送料無料、未満は 500 円
- カートはブラウザの localStorage に保存し、注文時にまとめて送信
- 価格と在庫は必ずサーバー側で再計算・確認する（ブラウザの値は信用しない）

## 発展課題

1. 注文履歴をメールアドレスで検索できる `GET /api/orders?email=...` を作る
2. 管理者用の商品追加・在庫更新 API を作る（認証付き）
3. クーポンコード（例: `RUST10` で 10% 引き）に対応する
4. カートをサーバー側（セッション）で持つように変える
