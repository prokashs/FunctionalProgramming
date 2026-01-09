//-Higher-Order Functions (HOF) are functions that take other functions as
// arguments or return functions as their result.
// Here is an example of a higher-order function in Rust:
fn hof(){
    let filter = |predicate: fn(&i32) -> bool, xs: Vec<i32>| {
        xs.into_iter().filter(predicate).collect::<Vec<i32>>()
    };
    let is_even = |x: &i32| x % 2 == 0;
    let even_numbers = filter(is_even, vec![1, 2, 3, 4, 5, 6]);
    println!("{:?}", even_numbers); // Output: [2, 4, 6]
}

//- Currying is the process of transforming a function that takes multiple arguments
// into a series of functions that each take a single argument.
// Here is an example of currying in Rust:
fn currying(){
    fn add(x: i32) -> impl Fn(i32) -> i32 {
        move |y| x + y
    }
    let add5 = add(5);
    println!("{}", add5(10)); // Output: 15
}

//- Monads are a type of abstract data type used to represent computations
// instead of data in the domain model. Rust's Option and Result types are examples of monads.
// Here is an example of using the Option monad in Rust:

fn monads(){
    let x = Some(2);
    let result = x.and_then(|x| Some(x + 1));
    println!("{:?}", result); // Output: Some(3)
}

//-There are libraries available in Rust that provide additional
// functional programming capabilities. One such library is fp-core.rs,
// which provides purely functional data structures and utilities to supplement
// the Rust Standard Library. To use this library, you can add it to your Cargo.toml file:
//
// [dependencies]
// fp-core = "0.1.9"
// Copy
// In conclusion, Rust incorporates several functional programming features
// that allow developers to write more expressive and concise code.
// By leveraging closures, iterators, higher-order functions, currying,
// and monads, Rust enables a functional programming style that can lead to
// more maintainable and efficient code.