
use std::collections::HashMap;

pub fn top_k_frequent(times: i32) {

    let nums = vec![1, 1, 1, 2, 2, 3];

    let mut frequency_map = HashMap::new();
    let mut map = HashMap::new();
    map.entry(1).or_insert_with(Vec::new).push(1);


    for v in nums {
        *frequency_map.entry(v).or_insert_with(|| 0) += 1;
    }

    print!("frequent map {:?}", frequency_map);

}