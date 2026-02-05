fn main() {
    println!("Weight on Mars: {}kg", weight_on_mars(100.0));

    weight_on_mars(100.0);
}



fn weight_on_mars(earth_weight: f32) -> f32 {
 earth_weight/ 9.81 * 3.711
}