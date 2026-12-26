use std::cmp::{min, Reverse, Ordering};
use std::collections::BinaryHeap;
use rand::RngExt;

pub fn max_heap() {
    let mut max_heap = BinaryHeap::new();
    let mut rng = rand::rng();


    for _ in 0..100 {
        max_heap.push(rng.random_range(1..=100));
    }

    while  let Some(value) = max_heap.pop() {
        println!("Current Max Value: {}", value);
    }
}

pub fn min_heap() {
    let mut min_heap = BinaryHeap::new();

    let mut ran = rand::rng();

    for _ in 0..100 {
        min_heap.push(Reverse(ran.random_range(1..100)));
    }

    while let Some(Reverse(value)) = min_heap.pop() {
        println!("Current Min Value: {}", value);
    }
}

pub fn min_heap_with_custom_struct() {
    let mut min_heap = BinaryHeap::new();
    let mut age_rnd = rand::rng();

    min_heap.push(Reverse(Person {
        name: "karthick".to_string(),
        age: 1,
        email: "3@example.com".to_string()
    }));

    min_heap.push(Reverse(Person {
        name: "karthick".to_string(),
        age: 1,
        email: "1@example.com".to_string()
    }));

    min_heap.push(Reverse(Person {
        name: "karthick".to_string(),
        age: 1,
        email: "0@example.com".to_string()
    }));


    for _ in 0..10 {
        let person = Person {
            name: format!("karthick_{}", age_rnd.random_range(1..35)),
            age: age_rnd.random_range(1..=100),
            email: format!("person{}@example.com", age_rnd.random_range(1..=100)),
        };
        min_heap.push(Reverse(person));
    }

    while let Some(Reverse(person)) = min_heap.pop() {
        println!("Current Min Person: {:?}", person);

    }


}

#[derive(Debug)]
struct Person {
    name: String,
    age: u32,
    email: String,
}


impl Ord for Person {
    fn cmp(&self, other: &Self) -> Ordering {
        self.age.cmp(&other.age).then_with(|| self.name.cmp(&other.name)).then_with(|| self.email.cmp(&other.email))
    }
}

impl Eq for Person {}

impl PartialEq<Self> for Person {
    fn eq(&self, other: &Self) -> bool {
        self.age == other.age && self.name == other.name && self.email == other.email
    }
}

impl PartialOrd<Self> for Person {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
