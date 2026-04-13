struct Book {
    title: String,
    author: String,
    year: u32,
    pages: u32,
}
fn main() {
    let book = Book {
        title: String::from("The Python Programming Language"),
        author: String::from("Guido van Rossum"),
        year: 2018,
        pages: 552,
    };
    let book2 = Book {
        title: String::from("The Rust Programming Language"),
        author: String::from("Steve Klabnik and Carol Nichols"),
        year: 2018,
        pages: 552,
    };
    let book3 = Book {
        title: String::from("let it be"),
        author: String::from("The Beatles"),
        year: 1970,
        pages: 120,
    };
    // Accessing the fields of the struct manually

    // println!("Book 1: {} by {} ({} pages)", book.title, book.author, book.pages);
    // println!("Book 2: {} by {} ({} pages)", book2.title, book2.author, book2.pages);
    // println!("Book 3: {} by {} ({} pages)", book3.title, book3.author, book3.pages);

    //using vector and iterating over it
    vec![book, book2, book3].iter().for_each(
        |b|  { println!("{} by {} ({} pages)", b.title, b.author, b.pages);
    });

    // Alternatively, we can use a for loop to iterate over the vector of books

    // let books = vec![book, book2, book3];
    // for temp in &books {
    //     println!("{} by {} ({} pages)", temp.title, temp.author, temp.pages);
    // }
    
}
