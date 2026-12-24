class Solution {

struct UInt8ArrayHash {
    size_t operator()(const std::array<uint8_t, 26>& arr) const noexcept {
        return std::hash<std::string_view>{}(
            std::string_view(reinterpret_cast<const char*>(arr.data()), arr.size())
        );
    }
};
public:
    vector<vector<string>> groupAnagrams(vector<string>& strs) {
        std::unordered_map<std::array<uint8_t, 26>, std::vector<string>, UInt8ArrayHash> mp;
        for (std::string& s : strs) {
            std::array<uint8_t, 26> counts{};
            for (unsigned char c : s){
                counts[c - 'a']++;
            }
            mp[counts].push_back(std::move(s));
        }

        std::vector<std::vector<std::string>> result;
        for (auto& [key, group] : mp){
            result.push_back(std::move(group));
        }
        return result;
    }
};
