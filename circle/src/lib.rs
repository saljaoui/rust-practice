use std::f64::consts::PI;

#[derive(Debug, Clone, Copy)]
pub struct Circle {
	pub center: Point,
	pub radius: f64,
}

impl Circle {
    pub fn new(x: f64, y: f64, r: f64) -> Self {
        Circle {
            center: Point::new(x, y),
            radius: r
        }
    }

    pub fn area(&self) -> f64 {
        self.radius.powf(2.0) * PI
    }

    pub fn diameter(&self) -> u64 {
        (self.radius * 2.0) as u64
    }

    pub fn intersect(&self, circle: Circle) -> bool {
        println!("{:?}", circle);
        println!("{:?}", self);

    let dx = self.center.0 - circle.center.0;
    let dy = self.center.1 - circle.center.1;
    let d = (dx * dx + dy * dy).sqrt();
    
    let sum = self.radius + circle.radius;
    let diff = (self.radius - circle.radius).abs();
    
    if d <= sum && d >= diff {
        return true;
    }
    false
}
}

#[derive(Debug, Clone, Copy)]
pub struct Point(
    pub f64,
    pub f64
);

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point (x, y)
    }

    pub fn distance(&self, point: Point) -> f64 {
        ((self.0 - point.0).powf(2.0) + (self.1 - point.1).powf(2.0)).sqrt()
    }
}