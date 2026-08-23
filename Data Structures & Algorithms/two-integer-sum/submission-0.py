class Solution:
    def twoSum(self, nums: List[int], target: int) -> List[int]:
        s = {}
        for i, x in enumerate(nums) :
            flag = s.get(x, -1)
            if flag == -1 :
                s[target - x] = i
            else :
                return [s[x], i]

        return []
            
