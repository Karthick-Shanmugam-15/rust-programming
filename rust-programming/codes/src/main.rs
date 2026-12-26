mod code;
mod practice;



use code::has_duplicate::has_duplicate;
use code::is_anagram::is_anagram;
use code::two_sum::two_sum;

use practice::priority_queue;

fn main() {
    let has_duplicate = has_duplicate(vec![1, 2, 3, 4, 5, 5, 8]);
    println!("Contains duplicate: {}", has_duplicate);

    let is_anagram = is_anagram("listen".to_string(), "silent".to_string());
    println!("Is anagram: {}", is_anagram);

    let two_sum_result = two_sum(vec![2, 7, 11, 15], 9);
    println!("Two sum result: {:?}", two_sum_result);

    let group_anagrams_result = code::group_anagrams::group_anagrams(vec!["eat".to_string(), "tea".to_string(), "tan".to_string(), "ate".to_string(), "nat".to_string(), "bat".to_string()]);
    println!("Group anagrams result: {:?}", group_anagrams_result);

    println!("=====Start Top K Frequent Result ======",);
    let top_k_frequent_result = code::top_k_frequent::top_k_frequent(2);
    println!("=====End Top K Frequent Result: {:?}======", top_k_frequent_result);

    priority_queue::pq();
}
