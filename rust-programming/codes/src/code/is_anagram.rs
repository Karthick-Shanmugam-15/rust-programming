pub fn is_anagram(s: String, t: String) -> bool {
    let mut s_arr = [0; 26];
    let mut t_arr = [0; 26];

    for c in s.chars() {
        s_arr[c as usize - 'a' as usize] += 1;
    }

    for c in t.chars() {
        t_arr[c as usize - 'a' as usize] += 1;
    }

    for i in 0..26 {
        if s_arr[i] != t_arr[i] {
            return false;
        }
    }

    true
}
