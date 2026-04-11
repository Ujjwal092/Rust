fn main(){
    println!("Hello, world!");
    add(5, 10);
}
fn add(a: i32, b: i32){
    let sum = a + b;
    println!("The sum of {} and {} is {}", a, b, sum);
}