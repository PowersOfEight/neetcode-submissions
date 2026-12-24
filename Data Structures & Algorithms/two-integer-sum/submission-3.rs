impl Solution {
    pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut diffs: std::collections::HashMap<i32,i32> = HashMap::with_capacity(nums.len());
        for (i, val) in nums.iter().enumerate() {
            if let Some(&x) = diffs.get(val) {
                return [x,i as i32].to_vec();
            } else {
                diffs.insert(target - val, i as i32);
            }
        }
        [-1,-1].to_vec()
    }
}
