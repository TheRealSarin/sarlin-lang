use std::collections::HashMap;

struct Pricing {
    price: i64,
    discount_percent: i32,
}

impl Pricing {
    fn discounted_total(&self, quantity: i32) -> i64 {
        let gross = self.price * i64::from(quantity);
        let discount = gross * i64::from(self.discount_percent) / 100;
        gross - discount
    }
}

struct Product {
    name: &'static str,
    category: &'static str,
    pricing: Pricing,
}

#[derive(Default)]
struct OrderTotals {
    gross: i64,
    net: i64,
    units: i64,
}

impl OrderTotals {
    fn record(&mut self, product: &Product, quantity: i32) {
        self.gross += product.pricing.price * i64::from(quantity);
        self.net += product.pricing.discounted_total(quantity);
        self.units += i64::from(quantity);
    }
}

#[derive(Default)]
struct Report {
    order_totals: OrderTotals,
    batches: i64,
}

impl Report {
    fn process(&mut self, product: &Product, quantity: i32) {
        self.order_totals.record(product, quantity);
    }

    fn complete_batch(&mut self) {
        self.batches += 1;
    }

    fn checksum(&self, hardware_units: i64, accessory_units: i64) -> i64 {
        self.order_totals.gross
            + self.order_totals.net
            + self.order_totals.units
            + self.batches
            + hardware_units
            + accessory_units
    }
}

fn main() {
    let products = vec![
        Product {
            name: "Keyboard",
            category: "hardware",
            pricing: Pricing {
                price: 7_500,
                discount_percent: 10,
            },
        },
        Product {
            name: "Monitor",
            category: "hardware",
            pricing: Pricing {
                price: 12_500,
                discount_percent: 20,
            },
        },
        Product {
            name: "Mouse",
            category: "accessory",
            pricing: Pricing {
                price: 2_500,
                discount_percent: 0,
            },
        },
        Product {
            name: "Dock",
            category: "hardware",
            pricing: Pricing {
                price: 30_000,
                discount_percent: 15,
            },
        },
    ];
    let mut category_units: HashMap<&str, i64> =
        HashMap::from([("hardware", 0), ("accessory", 0)]);
    let mut report = Report::default();

    for _ in 0..2_500_000 {
        for (position, product) in products.iter().enumerate() {
            let quantity = position as i32 + 1;
            report.process(product, quantity);
            *category_units.get_mut(product.category).unwrap() += i64::from(quantity);
        }
        report.complete_batch();
    }

    let hardware_units = category_units["hardware"];
    let accessory_units = category_units["accessory"];

    println!("{}", products[0].name.to_uppercase());
    println!("{}", report.order_totals.gross);
    println!("{}", report.order_totals.net);
    println!("{}", report.order_totals.units);
    println!("{}", report.batches);
    println!("{}", hardware_units);
    println!("{}", accessory_units);
    println!("{}", report.checksum(hardware_units, accessory_units));
}
