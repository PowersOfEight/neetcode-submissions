class Solution {
public:
    vector<int> twoSum(vector<int>& nums, int target) {
        std::vector<int> result(2);
        std::unordered_map<int, int> mp(nums.size());
        for (int i = 0; i < nums.size(); i++) {
            int val = nums[i];
            if (mp.count(val) > 0) {
                result[0] = mp[val];
                result[1] = i;
                break;
            } else {
                mp[target - val] = i;
            }
        }
        return result;
    }
};
