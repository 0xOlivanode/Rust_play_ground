fn main (){
    // Practicing Rust.
// variable declaration   
// x is an immutable variable by default here.
let y: i32 = 5;
println!("y is: {}",y);

// lets play around with this a little bit.

let x: i32 = 24 + 2;
println!("x is:{}",x);

// mutable variable.
let mut boys: i32 = 4;
println!("boys are: {boys}");

// shadowing 

let ball = 5;
let ball = ball + 1;
println! ("ball is: {ball}");

let c: i32 = 30;
let c: f32 = 30.8;


let g: i32 = "hello".len() as i32;
{
    let g: i32 = 45;
    println!("g is: {g}");

}
println!("g is: {g}");

//  constant 

const Jesus: &str = "LORD";
println!("Jesus is: {Jesus}");
}

