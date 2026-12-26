CREATE TABLE products (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT    NOT NULL,
    description TEXT    NOT NULL,
    price       INTEGER NOT NULL CHECK (price >= 0),   -- 円
    stock       INTEGER NOT NULL CHECK (stock >= 0),
    image       TEXT    NOT NULL                       -- 絵文字で代用
);

CREATE TABLE orders (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    customer_name TEXT    NOT NULL,
    email         TEXT    NOT NULL,
    subtotal      INTEGER NOT NULL,
    shipping      INTEGER NOT NULL,
    total         INTEGER NOT NULL,
    created_at    TEXT    NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE order_items (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    order_id   INTEGER NOT NULL REFERENCES orders(id),
    product_id INTEGER NOT NULL REFERENCES products(id),
    quantity   INTEGER NOT NULL CHECK (quantity > 0),
    unit_price INTEGER NOT NULL
);

INSERT INTO products (name, description, price, stock, image) VALUES
    ('フェリス Tシャツ',     'Rust のマスコットが胸元に。綿100%。', 3200, 20, '👕'),
    ('所有権マグカップ',     '借用はできても、所有者は一人だけ。', 1800, 15, '☕'),
    ('ライフタイムステッカー', '`a より長生きする耐水ステッカー。',   400, 100, '🏷️'),
    ('Cargo トートバッグ',   '依存クレートもまとめて運べる大容量。', 2600, 8, '👜'),
    ('unsafe 注意キャップ',  '責任は自分で持つ人のための帽子。',   2900, 5, '🧢'),
    ('ゼロコスト抽象化ノート', '書いた分だけ速くなる（気がする）。', 900, 0, '📓');
