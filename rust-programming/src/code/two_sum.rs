

pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut map = std::collections::HashMap::new();
    for idx in 0..nums.len() {
        let complement = target - nums[idx];
        if map.contains_key(&complement) {
            return vec![map[&complement], idx as i32];
        }
        map.insert(nums[idx], idx as i32);
    }
    vec![]
}