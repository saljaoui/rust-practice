pub fn add_curry(a: i32) -> impl Fn(i32) -> i32 {
    let closure = move |b: i32 | -> i32 {
        a + b
    };
    closure
}

pub fn twice(F: impl Fn(i32) -> i32 ) -> impl Fn(i32) -> i32 {
    let closure = move |b: i32| {
        F(F(b))
    };
    closure
}
