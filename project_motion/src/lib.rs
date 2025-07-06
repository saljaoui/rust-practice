
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ThrowObject {
    pub init_position: Object,
    pub init_velocity: Object,
    pub actual_position: Object,
    pub actual_velocity: Object,
    pub time: f32,
}

fn sound_soufian(val: f32) -> f32 {
    (val * 10.0).round() / 10.0
}

impl ThrowObject {
    pub fn new(init_position: Object, init_velocity: Object) -> ThrowObject {
        ThrowObject {
            init_position: init_position,
            init_velocity: init_velocity,
            actual_position: Object {x: 0.0, y: 0.0},
            actual_velocity: Object {x: 0.0, y: 0.0},
            time: 0.0
        }
    }
}

impl Iterator for ThrowObject {
  // next
  type Item = ThrowObject;
  fn next(&mut self) -> Option<Self::Item> {
        self.time += 1.0;
self.actual_velocity = Object { x: sound_soufian(self.init_velocity.x), y: sound_soufian(self.init_velocity.y - 9.8 * self.time) };

self.actual_position = Object {
    x: sound_soufian(self.init_position.x + self.init_velocity.x * self.time),
    y: sound_soufian(self.init_position.y + self.init_velocity.y * self.time - 0.5 * 9.8 * self.time * self.time),
};
        if self.actual_position.y <= 0.0 {
            return None;
        }
        Some(self.clone())
  }
}
