use std::collections::HashMap;

pub fn group_anagrams(strs: Vec<String>) -> Vec<Vec<String>> {

    let mut map = HashMap::new();

    for s in strs {
        let key = str_to_array(&s);
        map.entry(key)
            .or_insert_with(Vec::new)
            .push(s);
    }

    map.into_values().collect()
}

fn str_to_array(s: &String) -> [i32; 26] {
    let mut arr = [0; 26];

    for c in s.chars() {
        arr[c as usize - 'a' as usize] += 1;
    }

    arr
}