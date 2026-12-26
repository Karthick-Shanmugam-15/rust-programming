use std::collections::{BinaryHeap, HashMap};

pub fn top_k_frequent(times: i32) -> Vec<i32> {
    let nums = vec![1, 1, 1, 2, 2, 3];

    let mut frequency_map = HashMap::new();
    let mut map = HashMap::new();
    map.entry(1).or_insert_with(Vec::new).push(1);

    // * is needed to dereference manually as it wont work left hand side of assignment operator
    // but in case of method call, dereferencing is done automatically by rust compiler
    //for ex,aple, when you use a list and call a method on it, rust compiler will automatically dereference the list to call the method on the underlying type.
    for v in nums {
        *frequency_map.entry(v).or_insert_with(|| 0) += 1;
    }

    println!("frequent map {:?}", frequency_map);

    let mut heap = BinaryHeap::new();

    for (key, value) in frequency_map {
        heap.push((value, key));
    }

    let mut idx = 0;
    let mut result = Vec::new();
    while idx < times {
        if let Some((_, key)) = heap.pop() {
            result.push(key);
        }
        idx += 1;
    }
    
    result
}
