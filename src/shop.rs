use std::collections::BTreeMap;

struct Product {
    id: &'static str,
    category: &'static str,
    name: &'static str,
    price: u32,
}

const CATALOG: &[Product] = &[
    Product {
        id: "badge",
        category: "hot",
        name: "星形徽章",
        price: 25,
    },
    Product {
        id: "banner",
        category: "new",
        name: "风帆旗帜",
        price: 40,
    },
    Product {
        id: "marker",
        category: "pvp",
        name: "蓝队标记",
        price: 60,
    },
    Product {
        id: "lamp",
        category: "pve",
        name: "营地灯牌",
        price: 80,
    },
];

pub(crate) struct Shop {
    balance: u32,
    inventory: BTreeMap<&'static str, u32>,
}

impl Default for Shop {
    fn default() -> Self {
        Self {
            balance: 100,
            inventory: BTreeMap::new(),
        }
    }
}

impl Shop {
    pub(crate) fn reply(&mut self, command: &str) -> Option<String> {
        if let Some(category) = command.strip_prefix("SHOP ") {
            if !matches!(category, "all" | "hot" | "new" | "pvp" | "pve") {
                return Some("ERR INVALID_CATEGORY".into());
            }
            let products = CATALOG
                .iter()
                .filter(|p| category == "all" || p.category == category)
                .map(|p| format!("{}:{}:{}:{}", p.id, p.category, p.name, p.price))
                .collect::<Vec<_>>()
                .join(" ");
            return Some(format!("PRODUCTS {products}"));
        }
        if let Some(id) = command.strip_prefix("BUY ") {
            return Some(match self.buy(id) {
                Ok(()) => format!("BOUGHT {id} {}", self.balance),
                Err(reason) => format!("ERR {reason}"),
            });
        }
        match command {
            "BALANCE" => Some(format!("BALANCE {}", self.balance)),
            "INVENTORY" if self.inventory.is_empty() => Some("INVENTORY EMPTY".into()),
            "INVENTORY" => {
                let items = self
                    .inventory
                    .iter()
                    .map(|(id, count)| format!("{id}:{count}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                Some(format!("INVENTORY {items}"))
            }
            _ => None,
        }
    }

    fn buy(&mut self, id: &str) -> Result<(), &'static str> {
        let product = CATALOG
            .iter()
            .find(|p| p.id == id)
            .ok_or("UNKNOWN_PRODUCT")?;
        let balance = self
            .balance
            .checked_sub(product.price)
            .ok_or("INSUFFICIENT_FUNDS")?;
        let count = self
            .inventory
            .get(product.id)
            .copied()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or("INVENTORY_FULL")?;

        self.inventory.insert(product.id, count);
        self.balance = balance;
        Ok(())
    }
}
