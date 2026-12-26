// カートは { [productId]: quantity } の形で localStorage に保存する。
const FREE_SHIPPING = 5000;
const SHIPPING_FEE = 500;

const $ = (sel) => document.querySelector(sel);
const yen = (n) => "¥" + n.toLocaleString("ja-JP");
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

let products = [];
let cart = JSON.parse(localStorage.getItem("cart") || "{}");

function saveCart() {
  localStorage.setItem("cart", JSON.stringify(cart));
  renderCart();
}

async function loadProducts(q = "") {
  const res = await fetch("/api/products?q=" + encodeURIComponent(q));
  products = await res.json();
  renderProducts();
  renderCart();
}

function renderProducts() {
  const root = $("#products");
  if (products.length === 0) {
    root.innerHTML = `<p class="empty">該当する商品はありません</p>`;
    return;
  }
  root.innerHTML = products.map((p) => {
    const inCart = cart[p.id] || 0;
    const soldOut = p.stock - inCart <= 0;
    return `
      <article class="card">
        <div class="img">${esc(p.image)}</div>
        <h3>${esc(p.name)}</h3>
        <p class="desc">${esc(p.description)}</p>
        <p class="price">${yen(p.price)}</p>
        <p class="stock">${p.stock === 0 ? "在庫切れ" : `在庫 ${p.stock}`}</p>
        <button data-add="${p.id}" ${soldOut ? "disabled" : ""}>
          ${p.stock === 0 ? "売り切れ" : soldOut ? "在庫上限" : "カートに入れる"}
        </button>
      </article>`;
  }).join("");
}

function cartRows() {
  return Object.entries(cart)
    .map(([id, qty]) => ({ product: products.find((p) => p.id === Number(id)), qty }))
    .filter((r) => r.product);
}

function renderCart() {
  const rows = cartRows();
  const count = Object.values(cart).reduce((a, b) => a + b, 0);
  const subtotal = rows.reduce((s, r) => s + r.product.price * r.qty, 0);
  const shipping = subtotal === 0 || subtotal >= FREE_SHIPPING ? 0 : SHIPPING_FEE;

  $("#cart-count").textContent = count;
  $("#subtotal").textContent = yen(subtotal);
  $("#shipping").textContent = yen(shipping);
  $("#total").textContent = yen(subtotal + shipping);
  $("#cart-lines").innerHTML = rows.length === 0
    ? `<li class="empty">カートは空です</li>`
    : rows.map(({ product: p, qty }) => `
      <li>
        <span>${esc(p.image)} ${esc(p.name)}</span>
        <span class="qty">
          <button data-dec="${p.id}" aria-label="減らす">−</button>
          ${qty}
          <button data-inc="${p.id}" aria-label="増やす" ${qty >= p.stock ? "disabled" : ""}>＋</button>
        </span>
        <span>${yen(p.price * qty)}</span>
      </li>`).join("");
  renderProducts();
}

function changeQty(id, delta) {
  const next = (cart[id] || 0) + delta;
  if (next <= 0) delete cart[id];
  else cart[id] = next;
  saveCart();
}

document.addEventListener("click", (e) => {
  const t = e.target.closest("button");
  if (!t) return;
  if (t.dataset.add) changeQty(t.dataset.add, 1);
  if (t.dataset.inc) changeQty(t.dataset.inc, 1);
  if (t.dataset.dec) changeQty(t.dataset.dec, -1);
});

$("#cart-btn").onclick = () => ($("#cart").hidden = false);
$("#cart-close").onclick = () => ($("#cart").hidden = true);

let searchTimer;
$("#search").addEventListener("input", (e) => {
  clearTimeout(searchTimer);
  searchTimer = setTimeout(() => loadProducts(e.target.value), 250);
});

$("#checkout").addEventListener("submit", async (e) => {
  e.preventDefault();
  const err = $("#checkout-error");
  err.textContent = "";
  const form = new FormData(e.target);
  const items = Object.entries(cart).map(([id, quantity]) => ({ product_id: Number(id), quantity }));

  const res = await fetch("/api/orders", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ customer_name: form.get("customer_name"), email: form.get("email"), items }),
  });
  const body = await res.json();
  if (!res.ok) {
    err.textContent = body.error || "注文に失敗しました";
    await loadProducts($("#search").value); // 在庫表示を最新にする
    return;
  }

  cart = {};
  saveCart();
  e.target.reset();
  $("#cart").hidden = true;
  $("#done-body").innerHTML = `
    <p>注文番号 <strong>#${body.id}</strong>（${esc(body.customer_name)} 様）</p>
    <ul>${body.items.map((i) => `<li>${esc(i.name)} × ${i.quantity} … ${yen(i.unit_price * i.quantity)}</li>`).join("")}</ul>
    <p>送料 ${yen(body.shipping)} ／ 合計 <strong>${yen(body.total)}</strong></p>`;
  $("#done").showModal();
  loadProducts($("#search").value);
});

loadProducts();
