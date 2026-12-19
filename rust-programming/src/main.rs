mod code;

use code::has_duplicate::has_duplicate;
use code::is_anagram::is_anagram;

fn main() {
    let has_duplicate = has_duplicate(vec![1, 2, 3, 4, 5, 5, 8]);
    println!("Contains duplicate: {}", has_duplicate);

    let is_anagram = is_anagram("listen".to_string(), "silent".to_string());
    println!("Is anagram: {}", is_anagram);
}
