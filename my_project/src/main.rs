//<--------------------------- Functions and Parameters ----------------------------  
// fn main(){
//     println!("Hello, world!");
//     let result = add(5, 20);
//     println!("The sum is {}", result);

//     let str = String::from("Hello");
//     finder(str);
   
//     println!("The string is {}", a); 

    //here the ownership of the string has been moved to the finder function, so we cannot use it here anymore.

  
// fn add(a: i32, b: i32){
//     let sum = a + b;
//     println!("The sum of {} and {} is {}", a, b, sum);
// }


// fn add(a: i32, b: i32) -> i32{
//     a + b
// }

// fn finder(s: String){
//     println!("The string is {}", s);
// }


//------------------------ References and Borrowing ----------------------------
// fn main() {
//     let mut s = String::from("Hello");

//     println!("The string is {}", s);

//     read_only(&s); // immutable reference
//     println!("After read_only: {}", s);

//     mutable_change(&mut s); // mutable reference
//     println!("After mutable_change: {}", s);
// }

// fn read_only(str: &String) {
//     println!("Reading: {}", str);
// }

// fn mutable_change(str: &mut String) {
//     str.push_str(", world!");
//     println!("Modified: {}", str);
// }

//------------------------ Lifetimes ----------------------------
// fn main() {
//     let string1 = String::from("Hello2");
//     let string2 = String::from("World");
//   //if string1 > string2 -> string 1 ans else string 2 ans
//     let result = longest(&string1, &string2); //read only reference to the strings
//     println!("The longest string is: {}", result);
// }
// fn longest<'a>(s1: &'a str, s2: &'a str) -> &'a str {
//     if s1.len() > s2.len() {
//         s1
//     } else {
//         s2
//     }
// }

//------------------------ Mutable and Immutable References ----------------------------


//  fn main(){
//     let str  = String::from("Hello");
  
//     let str_ref = &str; // immutable reference to the string
//     println!("The string is: {}", str_ref);
    
//     //yha par immutable reference se string ko read kar sakte hai but modify nahi kar sakte hai.so str_ref wla sahi chl rha but str_mut_ref fails

//     let str_mut_ref = &mut str; // mutable reference to the string
//     str_mut_ref.push_str(", world!");
//     println!("The modified string is: {}", str_mut_ref);

// }

fn main() {
   let mut arr = [1, 2, 3, 4, 5]; //fixed size array place in stack memory
   println!("The array is: {:?}", arr); //and the array is immutable by default and contain elements of the same type
   arr[0] = 10; //this will give an error because the array is immutable but if we want to modify the array we can make it mutable by using the mut keyword before the variable name.
  

//    for i in arr{
//     println!("The element is: {}", i);
//    }

   for i in 0..arr.len(){ //this will give us the index of the array and we can use it to access the elements of the array.
    println!("The element at index {} is: {}", i, arr[i]);
   }


   for i in (1..=5).rev(){ //this will give us the index of the array in reverse order and we can use it to access the elements of the array in reverse order.
    println!("The element at index {} is: {}", i, arr[i-1]);
   } 


   let mut vec = vec![1, 2, 3, 4, 5]; //dynamic size array place in heap memory and the vector is mutable by default and contain elements of the same type
   println!("The vector is: {:?}", vec);
    vec.push(6); //this will add an element to the end of the vector and it will automatically resize the vector if it is full.
   println!("The modified vector is: {:?}", vec);



   let age = 10;
   if age < 18 {
    println!("You are a minor.");
   } else if age >= 18 && age < 65 {
    println!("You are an adult.");
   } else {
    println!("You are a senior.");
   }


   let mut counter = 0;
   let result  = loop{
     counter += 1;
     println!("Counter: {}", counter);
     if counter == 10 {
        break counter * 2; //this will break the loop and return the value of counter * 2 to the result variable.
     }
   };
   println!("The result is: {}", result);



   //tuple
   let a = (10, 'c', "Hello", true); //tuple is a collection of values of different types and it is immutable by default and it can contain elements of different types.
   println!("The tuple is: {:?}", a); //? is used to print the tuple in a readable format and it is used for debugging purposes.
   println!("The first element of the tuple is: {}", a.0); //this will give us the first element of the tuple and we can access the elements of the tuple using the dot notation and the index of the element.
   println!("The second element of the tuple is: {}", a.1); //this will
}