fn main() {

}

enum Geo {

    Rectangle(f64, f64),
    Circle(f64)
}

impl Geo {
    
    fn calculate_area(&self) -> f64 {

        match self {
            Geo::Rectangle(w, h) => w * h,
            Geo::Circle(radius) => 3.14 * radius * radius
        }
    }

    fn calculate_perimeter(&self) -> f64 {

        match self {
            Geo::Rectangle(w, h) => 2.0 * (w + h),
            Geo::Circle(radius) => 2.0 * 3.14 * radius
        }
    }
}
