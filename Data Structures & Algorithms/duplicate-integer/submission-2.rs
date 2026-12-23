impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut visited: HashSet<i32> = HashSet::with_capacity(nums.len());
        return nums.iter().any(|&x| !visited.insert(x));
    }
}
