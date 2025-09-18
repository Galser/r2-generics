use num_traits::ToPrimitive;

// First bversion - we can pass both 64 and 32 bits
// In the second - we can pass  any numbers
fn solve<T: ToPrimitive, U: ToPrimitive>(a: T, b: U) -> f64{
    let a_64 = a.to_f64().unwrap();
    let b_64 = b.to_f64().unwrap();

    (a_64.powi(2)+b_64.powi(2)).sqrt()
}

fn main() {
    let a:f32 = 3.0;
    let b:f64 = 4.0;

    println!("{}", solve(a, b));
}
