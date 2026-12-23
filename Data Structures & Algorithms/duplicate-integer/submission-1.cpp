class Solution {
public:
    bool hasDuplicate(vector<int>& nums) {
        std::unordered_set<int> visited;
        for (auto num : nums) {
            if (visited.count(num) == 0) {
                visited.insert(num);
            } else {
                return true;
            }
        }
        return false;
    }
};