class Solution:
    def twoSum(self, nums: List[int], target: int) -> List[int]:
        s = {}
        for i, x in enumerate(nums) :
            compliment = target - x

            if compliment in s :
                return [s[compliment], i]
            
            s[x] = i

        return []
            
