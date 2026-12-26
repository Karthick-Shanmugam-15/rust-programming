use std::cmp::Reverse;
use std::collections::BinaryHeap;



pub fn pq() {
    // by default, it's a max heap.
    // Reverse helps to achieve min heap.
    let mut heap = BinaryHeap::new();

    heap.push(Reverse(5));
    heap.push(Reverse(2));
    heap.push(Reverse(2));
    heap.push(Reverse(1));

    println!("Max value: {}", heap.peek().unwrap().0);

    while let Some(value) = heap.pop() {
        println!("{}", value.0);
    }
}