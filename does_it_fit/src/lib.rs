pub mod areas_volumes;
pub use areas_volumes::*;

pub fn area_fit(
    (x, y): (usize, usize),
    kind: areas_volumes::GeometricalShapes,
    times: usize,
    (a, b): (usize, usize),
) -> bool {
    println!(
        "x: {}, y: {}, kind: {:?}, times: {}, a: {}, b: {}",
        x, y, kind, times, a, b
    );
    let max = x * y;

    if GeometricalShapes::Square == kind {
        let res = square_area(a);
        if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else if GeometricalShapes::Circle == kind {
        let res = circle_area(a);
       if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else if GeometricalShapes::Rectangle == kind {
        let res = rectangle_area(a, b);
       if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else {
        let res = triangle_area(a, b);
        if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    }
}

pub fn volume_fit(
    (x, y, z): (usize, usize, usize),
    kind: areas_volumes::GeometricalVolumes,
    times: usize,
    (a, b, c): (usize, usize, usize),
) -> bool {
    let max = x * y * z;

    if GeometricalVolumes::Cube == kind {
        let res = cube_volume(a);
        if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else if GeometricalVolumes::Sphere == kind {
        let res = sphere_volume(a);
       if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else if GeometricalVolumes::Parallelepiped == kind {
        let res = parallelepiped_volume(a, b, c);
       if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else if GeometricalVolumes::TriangularPyramid == kind {
        let res = triangular_pyramid_volume(triangle_area(a, b), c);
       if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    } else {
        let res = cone_volume(a, b);
        if res as f64 * times as f64 <= max as f64 {
            return true;
        }
        false
    }
}




// pub fn volume_fit(
    // (x, y, z): (usize, usize, usize),
    // kind: GeometricalVolumes,
    // times: usize,
    // (a, b, c): (usize, usize, usize),
// ) -> bool {
    // generic_fits(
        // x * y * z,
        // match kind {
            // GeometricalVolumes::Cube => cube_volume(a) as _,
            // GeometricalVolumes::Sphere => sphere_volume(a),
            // GeometricalVolumes::Parallelepiped => parallelepiped_volume(a, b, c) as _,
            // GeometricalVolumes::TriangularPyramid => {
                // triangular_pyramid_volume(triangle_area(a, b), c)
            // }
            // GeometricalVolumes::Cone => cone_volume(a, b),
        // },
        // times,
    // )
// }