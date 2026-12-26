// `shop::cart` モジュール

pub struct Cart {
    items: Vec<(String, u32)>,
}

impl Cart {
    pub fn new() -> Self {
        Cart { items: Vec::new() }
    }

    pub fn add(&mut self, name: &str, price: u32) {
        println!("カートに追加: {name} ({price}円)");
        self.items.push((name.to_string(), price));
    }

    pub fn total(&self) -> u32 {
        self.items.iter().map(|(_, p)| p).sum()
    }
}
