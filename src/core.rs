//use std::slice::SliceSort;
fn sorted(_x: &[i32]) -> Vec<i32> {
    let mut v = vec![3, 1, 2];
    v.as_mut_slice().sort();
    v
}


/*
pub fn test_core() {

    let x = vec![2, 1];
    //let sorted_x = sorted(&sorted(&x));
    let sorted_x = sorted(sorted(&x).as_slice());

    assert_eq!(sorted_x, vec![1, 2]);

}
*/
pub fn test_core() {
    let x = vec![2, 1, 3];

    let tmp = sorted(&x);        // Vec lives long enough
    let sorted_x = sorted(&tmp);

    //- check if sorted
    assert_eq!(sorted_x, vec![1, 2,3]);
    println!("No assert !");

    //println!("Now assert !");
   // assert_eq!(sorted_x, vec![1, 2,4]);

    my_main();
}

fn my_main() {
    let x = vec![3, 1, 2];

    let sort = |x: Vec<i32>| -> Vec<i32> {
        let mut x = x;
        x.sort();
        x
    };

    let sorted_x = sort(x.clone()); // original x untouched
    let sorted_twice = sort(sort(x.clone())); // can chain

    println!("original: {:?}", x);          // [3,1,2]
    println!("sorted once: {:?}", sorted_x); // [1,2,3]
    println!("sorted twice: {:?}", sorted_twice); // [1,2,3]
}
