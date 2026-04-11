    fn main() { 
    let mut arr = vec![1, 2, 3];
    arr.push(4);
    arr.push(5);
    println!("{:?}", arr);
    println!("Length: {}", arr.len());
    println!("Capacity: {}", arr.capacity());
    println!("Is empty: {}", arr.is_empty());
    
    println!("{:p}", arr.as_ptr()); // Print the memory address of the first element in heap -> ye wla

        println!("{:p}", &arr); // Print the memory address of the vector itself (stack)

    println!("{:p}", &arr[0]); // Print the memory address of the first element in heap --> ye wla

    //ye first and 3 wla ka address same hai because they are stored in the same location in heap, but the second element (arr[1]) is stored in a different location in heap, so it has a different memory address.

    println!("{:p}", &arr[1]); // Print the memory address of the second element in heap
        
        //so &arr and arr[1]

    println!("{:p}", &arr[2]); // Print the memory address of the third element in heap

    for i in 0..arr.len(){
        println!("The element at index {}: {:p}", i, &arr[i]); // Print the memory address of each element in heap
    }

    let mut v: Vec<String> = Vec::new();
    v.push(String::from("Hello"));
    v.push(String::from("World"));
    v.push(String::from("Rust"));
    println!("{:?}", v);
    
    v.insert(1, String::from("Programming"));
    println!("{:?}", v);

    v.remove(2);
    println!("{:?}", v);
    println!("{:?}", v.get(6)); // This will return an Some Option<&String> because the index might be out of bounds, so we need to handle the case when the index is out of bounds. and when out of bound it will return None 

     let mut v = vec![1, 2, 3, 4, 5];
    // v.clear(); // This will remove all elements from the vector and make it empty.
    println!("{:?}", v);
    let a = &v[0..2]; // This will give us a slice of the vector from index 0 to index 1 (exclusive) and it will return a reference to the slice.
    println!("{:?}", a);

    let sum = add_elements(&v[0..2]); // This will pass a reference

    println!("The sum of the elements in the slice is: {}", sum);
    }
    //&[i32] is a slice of i32, which is a reference to a contiguous sequence of i32 values in memory. It is used to pass a portion of an array or vector to a function without having to copy the data. The function can then access the elements of the slice using indexing or iteration, but it cannot modify the original array or vector.
    fn add_elements(arr: &[i32]) -> i32 {
        let mut sum = 0;
        for i in arr {
            sum += i;   
        }
        sum
    }
    