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

