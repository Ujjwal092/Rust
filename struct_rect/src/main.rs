struct Rectangle {
    width:i32, //i32 is a 32-bit signed integer type in Rust. It can hold values from -2,147,483,648 to 2,147,483,647.

    //uint32 is a 32-bit unsigned integer type in Rust. It can hold values from 0 to 4,294,967,295. means it cannot hold negative values. 
    height:i32,
}

      //self == this
      
//method $self is a reference to the instance of the struct that the method is being called on. It allows us to access the fields of the struct within the method.

    impl Rectangle {

        fn new(width: i32, height: i32) -> Self {
            Self { width, height }
        }
        fn area(&self) -> i32 {
            self.width * self.height
        }
        fn double_area(&self) -> i32 {
            self.area() * 2
        }
        fn perimeter(&self) -> i32 {
            2 * (self.width + self.height)
        }
        fn compare(&self, other: &Rectangle) -> bool {
            self.area() > other.area()
        }
    }
struct Circle {
    radius: f64, //f64 is a 64-bit floating-point type in Rust. It can hold decimal values and is used for more precise calculations.
}

struct square {
    side: i32,
}


fn main() {
    // let mut rect1 = Rectangle {
    //     width: 30,
    //     height: 50,
    // };
    let mut rect1 =  Rectangle::new(30, 50);

    let mut rect2 = Rectangle::new(20, 40);

    println!("The area of the rectangle is {} square pixels.", rect1.area());

    println!("The double area of the rectangle is {} square pixels.", rect1.double_area());

    println!("The perimeter of the rectangle is {} pixels.", rect1.perimeter());

    if rect1.compare(&rect2) {
        println!("rect1 has a larger area than rect2.");
    } else {
        println!("rect2 has a larger area than rect1.");
    }
}



