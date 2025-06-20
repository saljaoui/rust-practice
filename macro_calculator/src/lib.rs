// use std::array;

use json::object;

#[derive(Debug)]
pub struct Food {
    pub name: String,
    pub calories: (String, String),
    pub proteins: f64,
    pub fats: f64,
    pub carbs: f64,
    pub nbr_of_portions: f64,
}


fn round_value(value: f64) -> f64 {
    let rounded = (value * 100.0).round() / 100.0;
    if (rounded * 10.0) % 1.0 == 0.0 {
        (rounded * 10.0).round() / 10.0
    } else {
        rounded
    }
}

pub fn calculate_macros(foods: &[Food]) -> json::JsonValue {
    let mut cals = 0.0;
    let mut carbs = 0.0;
    let mut proteins = 0.0;
    let mut fats = 0.0;

    for f in foods {
        println!("{:?}", f);
        let kcal_str = f.calories.1.trim_end_matches("kcal");
        if let Ok(kcal_val) = kcal_str.parse::<f64>() {
            cals += kcal_val * f.nbr_of_portions;
        }

        carbs += f.carbs * f.nbr_of_portions;
        proteins += f.proteins * f.nbr_of_portions;
        fats += f.fats * f.nbr_of_portions;
    }

    let data = object! {
        cals: round_value(cals),
        carbs: round_value(carbs),
        proteins: round_value(proteins),
        fats: round_value(fats)
    };

    data
}
