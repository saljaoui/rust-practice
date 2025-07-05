#[derive(Debug, Clone, PartialEq)]
pub struct Store {
    pub products: Vec<(String, f32)>,
}
impl Store {
    pub fn new(products: Vec<(String, f32)>) -> Store {
        Store { products }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Cart {
    pub items: Store,
    pub receipt: Vec<f32>
}

impl Cart {
    pub fn new() -> Cart {
        Cart {
            items: Store::new(vec![]),
            receipt: vec![]
        }
    }
    pub fn insert_item(&mut self, s: &Store, ele: String) {
        for p in &s.products {
            if p.0 == ele {
                self.items.products.push(p.clone());
            }
        }
    }
    pub fn generate_receipt(&mut self) -> Vec<f32> {
    // println!("{:?}", self.items.products);
    
    let vec_product_price = |vec: Vec<(String, f32)>| -> Vec<f32> {
        let mut res: Vec<f32> = vec![];
        for v in &vec {
            res.push(v.1);
        }
        res
    };

    let vec_product_price_lower_to_end = |mut vec: Vec<f32>| -> Vec<f32> {
        vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
        vec
    };

    let vec = vec_product_price_lower_to_end(vec_product_price(self.items.products.clone()));

    let free_item = vec.len() / 3;

    let mut last_price = 0.0;
    for i in free_item..vec.len() {
        last_price += vec[i]
    }

    let mut total_before_discount: f32 = 0.0;

    for i in 0..vec.len() {
        total_before_discount += vec[i]
    }

    let discount = total_before_discount - last_price;

        let mut last_res = vec![];
        for i in vec {
            let share = (i / total_before_discount) * discount;
            let final_price = i - share;
            last_res.push((final_price * 100.0).round() / 100.0) ;
        }

    self.receipt = last_res.clone();
    last_res
}
}


#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct Tests {
        carts: Vec<(Cart, Vec<f32>)>,
    }

    fn add_items(s: &Store, items: Vec<&str>, c: &mut Cart) {
        for item in items.iter() {
            c.insert_item(s, item.to_string());
        }
    }

    impl Tests {
        fn new() -> Tests {
            let store = Store::new(vec![
                (String::from("product A"), 1.23),
                (String::from("product B"), 23.1),
                (String::from("product C"), 3.12),
                (String::from("product D"), 9.75),
                (String::from("product E"), 1.75),
                (String::from("product F"), 23.75),
                (String::from("product G"), 2.75),
                (String::from("product H"), 1.64),
                (String::from("product I"), 15.23),
                (String::from("product J"), 2.10),
                (String::from("product K"), 54.91),
                (String::from("product L"), 43.99),
            ]);

            let mut c = Cart::new();
            let mut c1 = Cart::new();
            let mut c2 = Cart::new();
            let mut c3 = Cart::new();
            add_items(&store, vec!["product A", "product B", "product C"], &mut c);
            let sol = vec![1.17, 2.98, 22.06];
            add_items(
                &store,
                vec![
                    "product A",
                    "product B",
                    "product C",
                    "product D",
                    "product E",
                    "product F",
                    "product G",
                ],
                &mut c1,
            );
            let sol1 = vec![1.17, 1.67, 2.62, 2.98, 9.31, 22.05, 22.67];
            add_items(
                &store,
                vec![
                    "product A",
                    "product B",
                    "product C",
                    "product D",
                    "product E",
                    "product F",
                    "product G",
                    "product H",
                    "product I",
                ],
                &mut c2,
            );
            let sol2 = vec![1.16, 1.55, 1.65, 2.6, 2.94, 9.2, 14.38, 21.8, 22.42];
            add_items(
                &store,
                vec![
                    "product A",
                    "product B",
                    "product C",
                    "product D",
                    "product E",
                    "product F",
                    "product G",
                    "product H",
                    "product I",
                    "product J",
                    "product K",
                    "product L",
                ],
                &mut c3,
            );
            let sol3 = vec![
                1.18, 1.58, 1.69, 2.02, 2.65, 3.01, 9.39, 14.67, 22.25, 22.88, 42.38, 52.9,
            ];

            Tests {
                carts: vec![(c, sol), (c1, sol1), (c2, sol2), (c3, sol3)],
            }
        }
    }

    #[test]
    fn test_generate_receipt() {
        let cases = Tests::new();

        for (mut c, sol) in cases.carts.into_iter() {
            assert_eq!(c.generate_receipt(), sol);
            assert_eq!(c.receipt, sol);
        }
    }
}

