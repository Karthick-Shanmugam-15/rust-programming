use std::collections::HashSet;

pub fn has_duplicate(nums: Vec<i32>) -> bool {
    let mut set = HashSet::new();

    for value in nums {
        if set.contains(&value) {
            return true;
        }
        set.insert(value);
    }

    false
}
